use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::local_logger::rolling_buffer::RollingBufferGuard;

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum RepositoryProvider {
    #[default]
    GitHub,
    GitLab,
    Project,
}

impl fmt::Display for RepositoryProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepositoryProvider::GitHub => write!(f, "Github"),
            RepositoryProvider::GitLab => write!(f, "Gitlab"),
            RepositoryProvider::Project => write!(f, "Project"),
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RunEnvironment {
    GithubActions,
    GitlabCi,
    Buildkite,
    Circleci,
    Local,
}

impl fmt::Display for RunEnvironment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            RunEnvironment::GithubActions => "GitHub Actions",
            RunEnvironment::GitlabCi => "GitLab CI",
            RunEnvironment::Buildkite => "Buildkite",
            RunEnvironment::Circleci => "CircleCI",
            RunEnvironment::Local => "Local",
        };
        write!(f, "{name}")
    }
}

impl RunEnvironment {
    /// Start the live display of a command's output, titled `label`.
    ///
    /// This only affects the on-screen rendering: the raw output is always
    /// persisted to the runner log file. Returning `None` displays the output
    /// verbatim, which is what CI job logs expect.
    pub fn start_command_display(&self, label: &str) -> Option<RollingBufferGuard> {
        match self {
            RunEnvironment::Local => RollingBufferGuard::activate(label),
            RunEnvironment::GithubActions
            | RunEnvironment::GitlabCi
            | RunEnvironment::Buildkite
            | RunEnvironment::Circleci => None,
        }
    }
}

/// Authentication documentation, defined once so the messages that quote these
/// pages cannot drift apart.
pub const GITHUB_ACTIONS_AUTHENTICATION_DOCS_URL: &str =
    "https://codspeed.io/docs/integrations/ci/github-actions/configuration#authentication";
pub const GITHUB_ACTIONS_OIDC_DOCS_URL: &str =
    "https://codspeed.io/docs/integrations/ci/github-actions/configuration#oidc-recommended";
pub const GITLAB_CI_AUTHENTICATION_DOCS_URL: &str =
    "https://codspeed.io/docs/integrations/ci/gitlab-ci/configuration#authentication";
pub const CIRCLECI_AUTHENTICATION_DOCS_URL: &str =
    "https://codspeed.io/docs/integrations/ci/circleci/configuration#authentication";
pub const CIRCLECI_OIDC_DOCS_URL: &str =
    "https://codspeed.io/docs/integrations/ci/circleci/configuration#oidc-recommended";
pub const BUILDKITE_DOCS_URL: &str = "https://codspeed.io/docs/integrations/ci/buildkite";

impl RunEnvironment {
    /// The authentication section of this run environment's documentation.
    ///
    /// Buildkite covers its token as a setup step rather than in a section, so
    /// its guide page stands in. Local runs have nothing to link.
    pub fn authentication_docs_url(&self) -> Option<&'static str> {
        match self {
            RunEnvironment::GithubActions => Some(GITHUB_ACTIONS_AUTHENTICATION_DOCS_URL),
            RunEnvironment::GitlabCi => Some(GITLAB_CI_AUTHENTICATION_DOCS_URL),
            RunEnvironment::Circleci => Some(CIRCLECI_AUTHENTICATION_DOCS_URL),
            RunEnvironment::Buildkite => Some(BUILDKITE_DOCS_URL),
            RunEnvironment::Local => None,
        }
    }
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RunEnvironmentMetadata {
    #[serde(rename = "ref")]
    pub ref_: String,
    pub head_ref: Option<String>,
    pub base_ref: Option<String>,
    pub owner: String,
    pub repository: String,
    pub event: RunEvent,
    pub sender: Option<Sender>,
    pub local_data: Option<LocalData>,
    pub repository_root_path: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum RunEvent {
    Push,
    PullRequest,
    WorkflowDispatch,
    Schedule,
    Local,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LocalData {
    pub expected_run_parts_count: u32,
}

/// Each execution of the CLI maps to a `RunPart`.
///
/// Several `RunParts` can be aggregated in a single `Run` thanks to this data.
#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RunPart {
    /// A unique identifier of the `Run` on the run environment
    ///
    /// For example, the `runId` on Github Actions
    pub run_id: String,

    /// The attempt of the `Run` on a run environment that re-runs a run in place.
    ///
    /// For example, the `runAttempt` on Github Actions
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run_attempt: Option<u32>,

    /// Uniquely identify a `RunPart` within a `Run`.
    ///
    /// This id can be the same between `RunParts` of different `Runs`.
    pub run_part_id: String,

    /// The name of the job. For example, on Github Actions, the workflow name.
    ///
    /// This is **not** unique between executions of the CLI, even between matrix jobs.
    pub job_name: String,

    /// Some relevant metadata.
    ///
    /// This can include matrix and strategy for GithubActions,
    /// some relevant env values.
    ///
    /// We use a `BTreeMap` and not a `HashMap` to keep insert order for
    /// `serde_json` serialization.
    pub metadata: BTreeMap<String, Value>,
}

impl RunPart {
    /// Returns a new `RunPart` with the given suffix appended to `run_part_id`.
    ///
    /// The suffix is a structured key-value map that gets:
    /// - serialized as JSON and appended to `run_part_id` (e.g. `job_name-{"executor":"valgrind","run-index":0}`)
    /// - merged into the `metadata` field
    ///
    /// This is used to differentiate multiple uploads within the same run
    /// (e.g., different executors, or multiple invocations in the same CI job).
    pub fn with_suffix(mut self, suffix: BTreeMap<String, Value>) -> Self {
        if suffix.is_empty() {
            return self;
        }
        let suffix_str = serde_json::to_string(&suffix).expect("Unable to serialize suffix");
        self.run_part_id = format!("{}-{}", self.run_part_id, suffix_str);
        self.metadata.extend(suffix);
        self
    }
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Sender {
    pub id: String,
    pub login: String,
}
