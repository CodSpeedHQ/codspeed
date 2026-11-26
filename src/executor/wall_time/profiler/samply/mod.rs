//! Samply profiler integration.

use crate::cli::InternalCommands;
use crate::cli::samply::SamplyArgs;
use crate::executor::ExecutorConfig;
#[cfg(target_os = "linux")]
use crate::executor::config::WalltimeUnwinding;
use crate::executor::helpers::command::CommandBuilder;
#[cfg(target_os = "linux")]
use crate::executor::helpers::env::suppress_go_perf_unwinding_warning;
use crate::executor::helpers::run_with_sudo::wrap_with_sudo;
use crate::executor::shared::fifo::FifoBenchmarkData;
use crate::executor::wall_time::profiler::Profiler;
#[cfg(target_os = "linux")]
use crate::executor::wall_time::profiler::unwinding::resolve_unwinding;
use crate::prelude::*;
use crate::system::SystemInfo;
use async_trait::async_trait;
use runner_shared::artifacts::ArtifactExt;
use runner_shared::artifacts::ExecutionTimestamps;
use runner_shared::metadata::WalltimeMetadata;
use std::path::Path;
use std::path::PathBuf;

use super::NO_BENCHMARKS_DETECTED_WARNING;
use super::WALLTIME_METADATA_CURRENT_VERSION;

const SAMPLY_OUTPUT_FILE_NAME: &str = "samply-profile.json.gz";

pub struct SamplyProfiler {
    /// Set by [`Profiler::wrap_command`]. Currently unused after `wrap_command`
    /// returns — samply writes the file itself — but we hold onto it so future
    /// `finalize` work (e.g. validation, conversion) has the path on hand.
    output_path: Option<PathBuf>,
    /// Scratch directory the profiled runtime drops its V8 code logs into, set
    /// by [`Profiler::wrap_command`]. Owned here so it outlives the samply child
    /// that reads the logs back and is removed once profiling is done; keeping
    /// it out of the profile folder means it isn't bundled into the upload.
    v8_log_dir: Option<tempfile::TempDir>,
    /// macOS only: set in [`Profiler::setup`] when the `bash` resolved on PATH
    /// is Apple-signed and samply can't profile it, so [`Profiler::wrap_command`]
    /// must prepend brew's bin dir to PATH.
    #[cfg(target_os = "macos")]
    needs_brew_bash: std::cell::Cell<bool>,
}

impl SamplyProfiler {
    pub fn new() -> Self {
        Self {
            output_path: None,
            v8_log_dir: None,
            #[cfg(target_os = "macos")]
            needs_brew_bash: std::cell::Cell::new(false),
        }
    }
}

#[async_trait(?Send)]
impl Profiler for SamplyProfiler {
    #[cfg(target_os = "linux")]
    fn kernel_sampling_rate(&self, requested: u32) -> u32 {
        use std::time::Duration;

        // Samply rounds to whole nanoseconds before converting back to Hz for perf_event_open.
        let interval = Duration::from_secs_f64(1.0 / f64::from(requested));
        (Duration::from_secs(1).as_nanos() / interval.as_nanos()) as u32
    }

    async fn setup(
        &self,
        _system_info: &SystemInfo,
        _setup_cache_dir: Option<&Path>,
    ) -> anyhow::Result<()> {
        // samply can't profile Apple-signed bash. Only do the brew dance if the
        // bash that samply would actually exec (the first `bash` on PATH) is
        // signed; if a compatible (ad-hoc-signed) bash is already first on PATH,
        // we're done.
        #[cfg(target_os = "macos")]
        {
            use crate::executor::helpers::homebrew;
            if bash_in_path_is_compatible()? {
                return Ok(());
            }

            self.needs_brew_bash.set(true);
            if !homebrew::is_installed("bash") {
                confirm_bash_install()?;
                homebrew::install("bash")?;
            }
        }

        Ok(())
    }

    async fn wrap_command(
        &mut self,
        mut cmd_builder: CommandBuilder,
        config: &ExecutorConfig,
        profile_folder: &Path,
        requires_sudo: bool,
    ) -> anyhow::Result<CommandBuilder> {
        let output_path = profile_folder.join(SAMPLY_OUTPUT_FILE_NAME);

        // samply is bundled into this binary as the `samply` subcommand;
        // re-exec ourselves so we don't depend on a system install.
        let mut args: Vec<std::ffi::OsString> = vec![
            "record".into(),
            "--presymbolicate".into(),
            "--no-open".into(),
            "--save-only".into(),
            "--rate".into(),
            config.walltime_sampling_rate_hz.to_string().into(),
            "-o".into(),
            output_path.clone().into(),
        ];
        // Unwinding knobs are Linux-only in samply.
        #[cfg(target_os = "linux")]
        {
            let unwinding = resolve_unwinding(&config.command, config.walltime_unwinding);
            if unwinding == WalltimeUnwinding::FramePointer {
                suppress_go_perf_unwinding_warning();
            }
            args.extend(["--unwinding-mode".into(), unwinding.to_string().into()]);
        }
        #[cfg(not(target_os = "linux"))]
        if config.walltime_unwinding.is_some() {
            bail!("Samply unwinding options are only supported on Linux");
        }
        args.push("--".into());
        let samply_builder = InternalCommands::Samply(SamplyArgs { args }).get_command_builder()?;

        cmd_builder.wrap_with(samply_builder);

        cmd_builder.envs([
            // Disable JIT classification as it produces duplicates symbols in
            // Node.js for the Interpreter frames.
            ("SAMPLY_DISABLE_JIT_CLASSIFICATION", "1"),
            ("SAMPLY_USE_DEBUGINFOD", "1"),
            // TODO(COD-2701): Implement this properly
            (
                "SAMPLY_BREAKPAD_SYMBOL_SERVER",
                "https://symbols.mozilla.org/,https://symbols.electronjs.org/",
            ),
        ]);

        let v8_log_dir = tempfile::tempdir().context("failed to create V8 code log directory")?;
        cmd_builder.env("CODSPEED_V8_LOG", v8_log_dir.path());

        // Extra hardware events to capture alongside the sampling event,
        // stored by samply as per-sample delta columns in the profile, as
        // `<name>:<type>:<config>` specs resolved for the CPU we run on.
        // samply degrades gracefully to cycles-only sampling when the PMU
        // can't deliver them, so this is safe to request unconditionally.
        // Linux only: the events go through perf_event_open.
        #[cfg(target_os = "linux")]
        cmd_builder.env(
            "SAMPLY_PERF_EVENTS",
            runner_shared::perf_event::PerfEvent::all_events()
                .iter()
                .filter_map(|event| event.to_samply_spec())
                .join(","),
        );

        // If `setup` decided the bash on PATH is Apple-signed, prepend brew's
        // bin so samply's spawned shell resolves to the ad-hoc-signed brew bash
        // instead. Only the samply child's PATH is touched.
        #[cfg(target_os = "macos")]
        if self.needs_brew_bash.get() {
            use crate::executor::helpers::homebrew;
            let brew_bin = homebrew::prefix()?.join("bin");
            let existing = std::env::var_os("PATH").unwrap_or_default();
            let mut new_path = std::ffi::OsString::from(brew_bin);
            if !existing.is_empty() {
                new_path.push(":");
                new_path.push(&existing);
            }
            cmd_builder.env("PATH", new_path);
        }

        self.output_path = Some(output_path);
        self.v8_log_dir = Some(v8_log_dir);
        // When the benchmark was reparented out of samply's subtree, samply needs
        // sudo to observe it; otherwise it records its own descendants unprivileged.
        let cmd_builder = if requires_sudo {
            wrap_with_sudo(cmd_builder)?
        } else {
            cmd_builder
        };
        Ok(cmd_builder)
    }

    async fn finalize(
        &self,
        fifo_data: &FifoBenchmarkData,
        timestamps: &ExecutionTimestamps,
        profile_folder: &Path,
    ) -> anyhow::Result<()> {
        let Some(integration) = fifo_data.integration.clone() else {
            warn!("{NO_BENCHMARKS_DETECTED_WARNING}");
            return Ok(());
        };

        #[allow(deprecated)]
        let metadata = WalltimeMetadata {
            version: WALLTIME_METADATA_CURRENT_VERSION,
            integration,
            uri_by_ts: timestamps.uri_by_ts.clone(),
            markers: timestamps.markers.clone(),

            // These fields aren't required in samply, since we symbolicate client-side.
            ignored_modules_by_pid: Default::default(),
            artifacts: Default::default(),

            // Deprecated fields below are no longer used
            debug_info_by_pid: Default::default(),
            ignored_modules: Default::default(),
        };
        metadata.save_to(profile_folder).unwrap();

        if let Err(e) = timestamps.save_to(profile_folder) {
            warn!("Failed to save execution timestamps: {e:?}");
        }

        Ok(())
    }
}

/// Return `true` if the first `bash` on `PATH` can be profiled by samply.
/// Compatible bashes (e.g. Homebrew's) are ad-hoc-signed and show
/// `Signature=adhoc`; the system `/bin/bash` is signed with an `Authority=`
/// line and is incompatible. Anything we can't classify is treated as
/// incompatible so we err on the side of installing the brew bash.
#[cfg(target_os = "macos")]
fn bash_in_path_is_compatible() -> anyhow::Result<bool> {
    use std::process::Command;

    let which = Command::new("/usr/bin/which")
        .arg("bash")
        .output()
        .context("failed to spawn `which bash`")?;
    if !which.status.success() {
        // No bash on PATH at all — samply will fail. Force the brew install
        // path so we end up with one.
        return Ok(false);
    }
    let bash_path = String::from_utf8_lossy(&which.stdout).trim().to_owned();

    // `codesign -dv` writes to stderr.
    let codesign = Command::new("/usr/bin/codesign")
        .args(["-dv", "--verbose=2", &bash_path])
        .output()
        .context("failed to spawn `codesign`")?;
    let info = String::from_utf8_lossy(&codesign.stderr);
    Ok(info.contains("Signature=adhoc") || info.contains("flags=0x2(adhoc)"))
}

#[cfg(target_os = "macos")]
fn confirm_bash_install() -> anyhow::Result<()> {
    use crate::executor::helpers::confirm::confirm_default_yes;

    let accepted = confirm_default_yes(
        "CodSpeed depends on bash for benchmark execution, but can't use /bin/bash because system executables are signed in a way that prevents profiling. Because of this, we need to install bash with Homebrew. This is a one-time setup, your system bash is untouched.",
        "Run `brew install bash` now?",
    );
    if !accepted {
        bail!("Declined; cannot continue without an unsigned bash");
    }
    Ok(())
}
