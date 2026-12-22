use crate::executor::ExecutorConfig;
use crate::executor::RunnerMode;
use crate::executor::config::SimulationTool;
use crate::executor::helpers::env::{build_path_env, get_base_injected_env};
use crate::executor::helpers::get_bench_command::get_bench_command;
use crate::executor::helpers::run_command_with_log_pipe::run_command_with_log_pipe;
use crate::executor::valgrind::helpers::ignored_objects_path::get_objects_path_to_ignore;
use crate::executor::valgrind::helpers::python::is_free_threaded_python;
use crate::instruments::mongo_tracer::MongoTracer;
use crate::prelude::*;
use std::env::consts::ARCH;
use std::fs::canonicalize;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use tempfile::TempPath;
use tokio::process::Command;

/// Builds the Valgrind argument list for the given simulation tool.
fn get_valgrind_args(tool: &SimulationTool, config: &ExecutorConfig) -> Vec<String> {
    let mut args: Vec<String> = [
        "-q",
        // `-q` otherwise hides the report of an instruction Valgrind cannot decode.
        "--sigill-diagnostics=yes",
        "--trace-children=yes",
        "--cache-sim=yes",
        "--I1=32768,8,64",
        "--D1=32768,8,64",
        "--LL=8388608,16,64",
        "--deterministic-rng=yes",
        "--collect-systime=nsec",
        "--read-inline-info=yes",
    ]
    .iter()
    .map(|x| x.to_string())
    .collect();

    if config.simulation_track_subprocess {
        args.push("--instr-atstart=inherit".to_string());
        args.push("--separate-threads=yes".to_string());
    } else {
        args.push("--instr-atstart=no".to_string());
        args.push("--separate-threads=no".to_string());
    }

    match tool {
        SimulationTool::Callgrind => {
            if config.cycle_estimation {
                args.push("--cycle-estimation=yes".to_string());
                if config.rep_bulk_cost {
                    args.push("--rep-bulk-cost=yes".to_string());
                }
            }

            args.push("--tool=callgrind".to_string());
            args.push("--compress-strings=no".to_string());
            args.push("--combine-dumps=yes".to_string());
            args.push("--dump-line=no".to_string());
            // Separate every function by its whole call stack, so shared
            // native code (e.g. V8 builtins between JS functions) doesn't join
            // unrelated call chains. Tail jumps replace the jumping frame
            // instead of nesting, which keeps those stacks shallow.
            args.push("--separate-callers=all".to_string());
            args.push("--pop-on-jump".to_string());
        }
        SimulationTool::Tracegrind => {
            args.push("--tool=tracegrind".to_string());
        }
    }

    let children_skip_patterns = ["*esbuild"];
    args.push(format!(
        "--trace-children-skip={}",
        children_skip_patterns.join(",")
    ));

    // Internal subcommands run through the runner's own executable, which may
    // carry file capabilities that valgrind refuses to run by default. They
    // do not need those capabilities.
    if let Ok(self_exe) = crate::cli::self_exe() {
        args.push(format!("--allow-file-caps={}", self_exe.display()));
    }

    if config.fair_sched {
        args.push("--fair-sched=yes".to_string());
    }

    args
}

/// Creates the shell script on disk and returns the path to it.
fn create_run_script() -> anyhow::Result<TempPath> {
    // The command is wrapped in a shell script, which executes it in a
    // subprocess and then writes the exit code to a file. The process will
    // always exit with status code 0, unless valgrind fails.
    //
    // Args:
    // 1. The command to execute
    // 2. The path to the file where the exit code will be written
    const WRAPPER_SCRIPT: &str = r#"#!/usr/bin/env bash
bash -c "$1"
status=$?
echo -n "$status" > "$2"
"#;

    let rwx = std::fs::Permissions::from_mode(0o777);
    let mut script_file = tempfile::Builder::new()
        .suffix(".sh")
        .permissions(rwx)
        .tempfile()?;
    script_file.write_all(WRAPPER_SCRIPT.as_bytes())?;

    // Note: We have to convert the file to a path to be able to execute it.
    // Otherwise this will fail with 'File is busy' error.
    Ok(script_file.into_temp_path())
}

/// Dumps every per-process `valgrind.<pid>.log` in the folder to help debug a failure.
/// Logs of processes killed by a signal are printed as errors, the others at debug level.
///
/// Returns whether a process was killed because Valgrind could not decode an instruction.
fn dump_valgrind_logs(profile_folder: &Path) -> bool {
    let mut decode_failure = false;
    for entry in std::fs::read_dir(profile_folder).into_iter().flatten() {
        let Ok(path) = entry.map(|e| e.path()) else {
            continue;
        };
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name.starts_with("valgrind.") && name.ends_with(".log") {
            let contents = std::fs::read_to_string(&path).unwrap_or_default();
            if contents.contains("Process terminating with default action of signal") {
                error!("{}: {contents}", path.display());
                decode_failure |= is_unrecognised_instruction_crash(&contents);
            } else {
                debug!("{}: {contents}", path.display());
            }
        }
    }
    decode_failure
}

/// The decoder prints `unhandled instruction` with `--sigill-diagnostics=yes`. Natively invalid
/// instructions such as `ud2` also raise SIGILL, but without this line.
fn is_unrecognised_instruction_crash(log: &str) -> bool {
    log.contains("unhandled instruction")
        && log.contains("Process terminating with default action of signal 4 (SIGILL)")
}

pub async fn measure(
    config: &ExecutorConfig,
    profile_folder: &Path,
    mongo_tracer: &Option<MongoTracer>,
) -> Result<()> {
    // Warn if using experimental Tracegrind
    if config.simulation_tool == SimulationTool::Tracegrind {
        warn!("Tracegrind is still experimental and may not work as expected");
    }

    // Create the command
    let mut cmd = Command::new("setarch");
    cmd.arg(ARCH).arg("--addr-no-randomize");
    // Configure the environment
    cmd.envs(get_base_injected_env(
        RunnerMode::Simulation,
        profile_folder,
        config,
    ));

    // Free-threaded Python (GIL disabled) does not support PYTHONMALLOC=malloc
    // and refuses to start with it set.
    if !config.disable_pythonmalloc_override
        && !is_free_threaded_python(config.working_directory.as_deref().map(Path::new))
    {
        cmd.env("PYTHONMALLOC", "malloc");
    }

    cmd.env("PATH", build_path_env(config.enable_introspection)?);

    if let Some(cwd) = &config.working_directory {
        let abs_cwd = canonicalize(cwd)?;
        cmd.current_dir(abs_cwd);
    }
    // Configure valgrind
    let valgrind_args = get_valgrind_args(&config.simulation_tool, config);
    // Use the %p placeholder for per-process logs to avoid conflicts.
    let log_path = profile_folder.join("valgrind.%p.log");
    cmd.arg("valgrind").args(valgrind_args.iter());
    if config.simulation_tool == SimulationTool::Callgrind {
        cmd.args(
            get_objects_path_to_ignore()
                .iter()
                .map(|x| format!("--obj-skip={x}")),
        );
    }
    match config.simulation_tool {
        SimulationTool::Callgrind => {
            let profile_path = profile_folder.join("%p.out");
            cmd.arg(format!(
                "--callgrind-out-file={}",
                profile_path.to_str().unwrap()
            ));
        }
        SimulationTool::Tracegrind => {
            let profile_path = profile_folder.join("%p.tgtrace");
            cmd.arg(format!(
                "--tracegrind-out-file={}",
                profile_path.to_str().unwrap()
            ));
        }
    }
    cmd.arg(format!("--log-file={}", log_path.to_str().unwrap()).as_str());

    // Set the command to execute:
    let script_path = create_run_script()?;
    let cmd_status_path = tempfile::NamedTempFile::new().unwrap().into_temp_path();
    cmd.args([
        script_path.to_str().unwrap(),
        get_bench_command(config)?.as_str(),
        cmd_status_path.to_str().unwrap(),
    ]);

    // TODO: refactor and move this to the `Instruments` struct
    if let Some(mongo_tracer) = mongo_tracer {
        mongo_tracer.apply_run_command_transformations(&mut cmd)?;
    }

    debug!("cmd: {cmd:?}");
    let status = run_command_with_log_pipe(cmd)
        .await
        .map_err(|e| anyhow!("failed to execute the benchmark process. {e}"))?;
    debug!(
        "Valgrind exit code = {:?}, Valgrind signal = {:?}",
        status.code(),
        status.signal(),
    );

    // Check the valgrind exit code
    if !status.success() {
        dump_valgrind_logs(profile_folder);
        bail!("failed to execute valgrind");
    }

    // Check the exit code which was written to the file by the wrapper script.
    let cmd_status = {
        let content = std::fs::read_to_string(&cmd_status_path)?;
        content
            .parse::<u32>()
            .map_err(|e| anyhow!("unable to retrieve the program exit code. {e}"))?
    };
    debug!("Program exit code = {cmd_status}");
    if cmd_status != 0 {
        if dump_valgrind_logs(profile_folder) {
            bail!(
                "failed to execute the benchmark process, exit code: {cmd_status}. \
                 Valgrind could not decode a CPU instruction (see the log above). \
                 Please report it at https://github.com/CodSpeedHQ/codspeed/issues."
            );
        }
        bail!("failed to execute the benchmark process, exit code: {cmd_status}");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn safe_run(to_execute: &str) -> (u32, u32) {
        use std::process::Command;

        let script_path = create_run_script().unwrap();
        let out_status = tempfile::NamedTempFile::new().unwrap().into_temp_path();

        let mut cmd = Command::new(script_path.to_str().unwrap());
        cmd.args([to_execute, out_status.to_str().unwrap()]);

        let script_status = cmd.status().unwrap().code().unwrap() as u32;
        let out_status = std::fs::read_to_string(out_status)
            .unwrap()
            .parse::<u32>()
            .unwrap();

        (script_status, out_status)
    }

    #[test]
    fn test_unrecognised_instruction_crash_detection() {
        // Excerpts of logs written by Valgrind 3.26 with the runner's flags.
        const AMD64_AVX512: &str = "\
vex amd64->IR: unhandled instruction bytes: 0x62 0xF1 0x6D 0x48 0xFE 0xC1 0x31 0xC0 0xC3 0xF
==714599== valgrind: Unrecognised instruction at address 0x401020.
==714599== Process terminating with default action of signal 4 (SIGILL): dumping core
";
        const ARM64_SM4E: &str = "\
disInstr(arm64): unhandled instruction 0xCEC08420
==756085== valgrind: Unrecognised instruction at address 0x4000748.
==756085== Process terminating with default action of signal 4 (SIGILL): dumping core
";
        const UD2: &str = "\
==754570== valgrind: Unrecognised instruction at address 0x401020.
==754570== Process terminating with default action of signal 4 (SIGILL): dumping core
";
        // The program caught the SIGILL, e.g. to probe CPU features.
        const CAUGHT_SIGILL: &str = "\
disInstr(arm64): unhandled instruction 0xCEC08420
==756085== valgrind: Unrecognised instruction at address 0x4000748.
";

        assert!(is_unrecognised_instruction_crash(AMD64_AVX512));
        assert!(is_unrecognised_instruction_crash(ARM64_SM4E));
        assert!(!is_unrecognised_instruction_crash(UD2));
        assert!(!is_unrecognised_instruction_crash(CAUGHT_SIGILL));
    }

    #[test]
    fn test_run_wrapper_script() {
        temp_env::with_var("TEST_ENV_VAR", "test_value".into(), || {
            assert_eq!(safe_run("echo $TEST_ENV_VAR"), (0, 0));
        });

        assert_eq!(safe_run("ls"), (0, 0));
        assert_eq!(safe_run("exit 0"), (0, 0));
        assert_eq!(safe_run("exit 1"), (0, 1));
        assert_eq!(safe_run("exit 255"), (0, 255));

        assert_eq!(safe_run("ls; exit 1"), (0, 1));
        assert_eq!(safe_run("exit 1; ls"), (0, 1));

        assert_eq!(safe_run("test 1 = 1 && exit 42"), (0, 42));
        assert_eq!(safe_run("test 1 = 2 && exit 42"), (0, 1));
        assert_eq!(safe_run("test 1 = 1 || exit 42"), (0, 0));
        assert_eq!(safe_run("test 1 = 2 || exit 42"), (0, 42));

        const MULTILINE_ECHO_SCRIPT: &str = "echo \"Working\"
echo \"with\"
echo \"multiple lines\"";

        const MULTILINE_ECHO_WITH_SEMICOLONS: &str = "echo \"Working\";
echo \"with\";
echo \"multiple lines\";";

        const ENV_VAR_VALIDATION_SCRIPT: &str = "export MY_ENV_VAR=\"Hello\"
output=$(echo \"$MY_ENV_VAR\")
if [ \"$output\" != \"Hello\" ]; then
  echo \"Assertion failed: Expected 'Hello' but got '$output'\"
  exit 1
fi";

        const ENV_VAR_VALIDATION_FAIL_SCRIPT: &str = "MY_ENV_VAR=\"Wrong\"
output=$(echo \"$MY_ENV_VAR\")
if [ \"$output\" != \"Hello\" ]; then
  echo \"Assertion failed: Expected 'Hello' but got '$output'\"
  exit 1
fi";

        const DIRECTORY_CHECK_SCRIPT: &str = "cd /tmp
# Check that the directory is actually changed
if [ $(basename $(pwd)) != \"tmp\" ]; then
  exit 1
fi";
        assert_eq!(safe_run(MULTILINE_ECHO_SCRIPT), (0, 0));
        assert_eq!(safe_run(MULTILINE_ECHO_WITH_SEMICOLONS), (0, 0));
        assert_eq!(safe_run(DIRECTORY_CHECK_SCRIPT), (0, 0));
        assert_eq!(safe_run(ENV_VAR_VALIDATION_SCRIPT), (0, 0));
        assert_eq!(safe_run(ENV_VAR_VALIDATION_FAIL_SCRIPT), (0, 1));
    }
}
