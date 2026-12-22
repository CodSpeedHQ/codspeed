use async_trait::async_trait;
use git2::Repository;
use serde_json::Value;
use simplelog::SharedLogger;
use std::collections::BTreeMap;
use std::path::Path;

use crate::api_client::CodSpeedAPIClient;
use crate::executor::{ExecutorConfig, ExecutorName};
use crate::prelude::*;
use crate::system::SystemInfo;
use crate::upload::{
    LATEST_UPLOAD_METADATA_VERSION, ProfileArchive, RunIndexState, Runner, UploadMetadata,
};

use super::interfaces::{RepositoryProvider, RunEnvironment, RunEnvironmentMetadata, RunPart};

pub trait RunEnvironmentDetector {
    /// Detects if the runner is currently executed within this run environment.
    fn detect() -> bool;
}

/// Audience to be used when requesting OIDC tokens.
///
/// It will be validated when the token is used to authenticate with CodSpeed.
///
/// This value must match the audience configured in CodSpeed backend.
static OIDC_AUDIENCE: &str = "codspeed.io";

/// `RunEnvironmentProvider` is a trait that defines the necessary methods
/// for a continuous integration provider.
#[async_trait(?Send)]
pub trait RunEnvironmentProvider {
    /// Returns the logger for the RunEnvironment.
    fn get_logger(&self) -> Box<dyn SharedLogger>;

    /// Returns the repository provider for this RunEnvironment
    fn get_repository_provider(&self) -> RepositoryProvider;

    /// Returns the run environment of the current provider.
    fn get_run_environment(&self) -> RunEnvironment;

    /// Returns the metadata related to the RunEnvironment.
    fn get_run_environment_metadata(&self) -> Result<RunEnvironmentMetadata>;

    /// Return the metadata necessary to identify the `RunPart`
    fn get_run_provider_run_part(&self) -> Option<RunPart>;

    /// Build the suffix that differentiates uploads within the same run part.
    ///
    /// The suffix is a structured key-value map appended to `run_part_id` via
    /// [`RunPart::with_suffix`]. `orchestrator_suffix` contains data from the
    /// orchestrator (e.g. `{"executor": "valgrind"}`).
    ///
    /// The default implementation adds a `run-index` to support multiple CLI
    /// invocations in the same CI job. Providers where each invocation gets a
    /// fresh `run_id` (e.g. local) should override to skip the run-index.
    fn build_run_part_suffix(
        &self,
        run_part: &RunPart,
        repository_root_path: &str,
        orchestrator_suffix: BTreeMap<String, Value>,
    ) -> BTreeMap<String, Value> {
        let mut suffix = orchestrator_suffix;

        let run_index_state = RunIndexState::new(
            repository_root_path,
            &run_part.run_id,
            &run_part.run_part_id,
        );
        match run_index_state.get_and_increment() {
            Ok(run_index) => {
                suffix.insert("run-index".to_string(), Value::from(run_index));
            }
            Err(e) => {
                warn!("Failed to track run index: {e}. Continuing with index 0.");
                suffix.insert("run-index".to_string(), Value::from(0));
            }
        }

        suffix
    }

    /// Get the OIDC audience that must be used when requesting OIDC tokens.
    ///
    /// It will be validated when the token is used to authenticate with CodSpeed.
    fn get_oidc_audience(&self) -> &str {
        OIDC_AUDIENCE
    }

    /// Check the OIDC configuration for the current run environment, if supported.
    fn check_oidc_configuration(&mut self, _api_client: &CodSpeedAPIClient) -> Result<()> {
        Ok(())
    }

    /// Request an OIDC token for the current run environment, if supported.
    /// The requested token will be set to the `api_client` to be used to subsequent requests.
    ///
    /// For providers that do not support OIDC, or if the provider detects that OIDC is not in use, this is a no-op.
    async fn set_oidc_token(&self, _api_client: &mut CodSpeedAPIClient) -> Result<()> {
        Ok(())
    }

    /// Expose the CodSpeed run id to the next steps of the CI job.
    fn export_run_id(&self, _run_id: &str) -> Result<()> {
        Ok(())
    }

    /// Returns the metadata necessary for uploading results to CodSpeed.
    ///
    /// `orchestrator_run_part_suffix` is structured data from the orchestrator used to differentiate
    /// uploads within the same run (e.g. `{"executor": "valgrind"}`).
    async fn get_upload_metadata(
        &self,
        config: &ExecutorConfig,
        api_client: &CodSpeedAPIClient,
        system_info: &SystemInfo,
        profile_archive: &ProfileArchive,
        executor_name: ExecutorName,
        orchestrator_run_part_suffix: BTreeMap<String, Value>,
    ) -> Result<UploadMetadata> {
        let run_environment_metadata = self.get_run_environment_metadata()?;

        let commit_hash = self.get_commit_hash(&run_environment_metadata.repository_root_path)?;

        let run_part = self.get_run_provider_run_part().map(|run_part| {
            let suffix = self.build_run_part_suffix(
                &run_part,
                &run_environment_metadata.repository_root_path,
                orchestrator_run_part_suffix,
            );
            run_part.with_suffix(suffix)
        });

        Ok(UploadMetadata {
            version: Some(LATEST_UPLOAD_METADATA_VERSION),
            tokenless: api_client.token().is_none(),
            repository_provider: self.get_repository_provider(),
            run_environment_metadata,
            profile_archive_metadata: profile_archive.metadata.clone(),
            commit_hash,
            allow_empty: config.allow_empty,
            runner: Runner {
                name: "codspeed-runner".into(),
                version: crate::VERSION.into(),
                instruments: config.instruments.get_active_instrument_names(),
                executor: executor_name,
                exclude_allocations: config.exclude_allocations,
                macro_runner_config: read_macro_runner_config(Path::new(MACRO_RUNNER_CONFIG_PATH)),
                system_info: system_info.clone(),
            },
            run_environment: self.get_run_environment(),
            run_part,
        })
    }

    /// Returns the HEAD commit hash of the repository at the given path.
    fn get_commit_hash(&self, repository_root_path: &str) -> Result<String> {
        get_commit_hash_default_impl(repository_root_path)
    }
}

/// Where a CodSpeed Macro Runner writes the JSON object describing its configuration.
const MACRO_RUNNER_CONFIG_PATH: &str = "/etc/codspeed/macro-runner-config.json";

/// The JSON object at `path`, or `None` outside a macro runner. An unreadable or malformed file is
/// ignored so it never fails the upload.
fn read_macro_runner_config(path: &Path) -> Option<serde_json::Map<String, Value>> {
    let raw = match std::fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return None,
        Err(error) => {
            warn!("Ignoring {}, could not read it: {error}", path.display());
            return None;
        }
    };
    match serde_json::from_str(&raw) {
        Ok(config) => Some(config),
        Err(error) => {
            warn!("Ignoring {}, not a JSON object: {error}", path.display());
            None
        }
    }
}

fn get_commit_hash_default_impl(repository_root_path: &str) -> Result<String> {
    let repo = Repository::open(repository_root_path).context(format!(
        "Failed to open repository at path: {repository_root_path}"
    ))?;

    let commit_hash = repo
        .head()
        .and_then(|head| head.peel_to_commit())
        .context("Failed to get HEAD commit")?
        .id()
        .to_string();
    Ok(commit_hash)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run_environment::test_repository::create_git_repo;

    #[test]
    fn test_get_commit_hash() {
        let commit_hash = get_commit_hash_default_impl(env!("CARGO_MANIFEST_DIR")).unwrap();
        // ensure that the commit hash is correct, thus it has 40 characters
        assert_eq!(commit_hash.len(), 40);
    }

    #[test]
    fn test_get_commit_hash_of_sha256_repository() {
        let dir = tempfile::tempdir().unwrap();
        let head = create_git_repo(dir.path(), "sha256", "git@github.com:owner/repo.git");
        assert_eq!(head.len(), 64);

        let commit_hash = get_commit_hash_default_impl(dir.path().to_str().unwrap()).unwrap();
        assert_eq!(commit_hash, head);
    }

    #[test]
    fn test_read_macro_runner_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("macro-runner-config.json");
        assert_eq!(read_macro_runner_config(&path), None);
        assert_eq!(read_macro_runner_config(dir.path()), None);

        std::fs::write(
            &path,
            r#"{"macroAgentVersion":"0.4.0","runtimeConfig":{"isolation":"strict"}}"#,
        )
        .unwrap();
        let config = read_macro_runner_config(&path).unwrap();
        assert_eq!(config["macroAgentVersion"], "0.4.0");
        assert_eq!(config["runtimeConfig"]["isolation"], "strict");

        for malformed in ["", "not json", r#"["0.4.0"]"#, r#""0.4.0""#] {
            std::fs::write(&path, malformed).unwrap();
            assert_eq!(read_macro_runner_config(&path), None);
        }
    }
}
