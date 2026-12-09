use std::fmt::Display;

use crate::executor::ExecutorName;
use crate::prelude::*;
use crate::run_environment::{RepositoryProvider, RunEnvironment};
use console::style;
use gql_client::{Client as GQLClient, ClientConfig, GraphQLError};
use nestify::nest;
use serde::{Deserialize, Serialize};

pub struct CodSpeedAPIClient {
    gql_client: GQLClient,
    unauthenticated_gql_client: GQLClient,
    api_url: String,
    authentication: Authentication,
}

/// How the runner authenticates the uploads of a run, and the token it does so
/// with.
///
/// The runner cannot always tell which kind of token it was handed: GitLab CI
/// passes the OIDC token it issues through `CODSPEED_TOKEN`, exactly where a
/// static CodSpeed token would be, and only the API can tell the two apart. So
/// these variants name where the token came from, not what it turned out to be.
///
/// Deliberately not `Debug`: every variant but one holds a credential.
#[derive(Clone)]
pub enum Authentication {
    /// An OIDC token the runner minted from the run environment. Replaced before
    /// every upload, since a token expires an hour after it is minted.
    Oidc(String),
    /// The token the run was given through `--token` / `CODSPEED_TOKEN`.
    RunToken(String),
    /// A token obtained through `codspeed auth login`: either the one persisted
    /// for the selected profile, or one passed through `--oauth-token` /
    /// `CODSPEED_OAUTH_TOKEN`.
    CliLogin(String),
    /// No token at all. CodSpeed matches the upload to the job by looking for the
    /// run hash the runner prints, which only works for public repositories.
    Tokenless,
}

impl Authentication {
    pub fn token(&self) -> Option<&str> {
        match self {
            Authentication::Oidc(token)
            | Authentication::RunToken(token)
            | Authentication::CliLogin(token) => Some(token),
            Authentication::Tokenless => None,
        }
    }

    /// How to name it in the runner output.
    pub fn label(&self, run_environment: &RunEnvironment) -> String {
        match self {
            Authentication::Oidc(_) => format!("OIDC token minted by {run_environment}"),
            Authentication::RunToken(_) => "token from `CODSPEED_TOKEN`".to_owned(),
            Authentication::CliLogin(_) => "token from `codspeed auth login`".to_owned(),
            Authentication::Tokenless => {
                "tokenless, supported for public repositories only".to_owned()
            }
        }
    }
}

impl CodSpeedAPIClient {
    pub fn new(authentication: Authentication, api_url: String) -> Self {
        Self {
            gql_client: build_gql_api_client(authentication.token(), api_url.clone()),
            unauthenticated_gql_client: build_gql_api_client(None, api_url.clone()),
            api_url,
            authentication,
        }
    }

    /// A copy of this client, authenticating differently.
    pub fn with_authentication(&self, authentication: Authentication) -> Self {
        Self::new(authentication, self.api_url.clone())
    }

    pub fn token(&self) -> Option<&str> {
        self.authentication.token()
    }

    /// How this client authenticates. Not necessarily how it was built: with
    /// OIDC the token is rotated before every upload, in
    /// [`crate::run_environment::RunEnvironmentProvider::set_oidc_token`].
    pub fn authentication(&self) -> &Authentication {
        &self.authentication
    }

    /// The single mutation point for the credentials.
    pub fn set_authentication(&mut self, authentication: Authentication) {
        self.gql_client = build_gql_api_client(authentication.token(), self.api_url.clone());
        self.authentication = authentication;
    }
}

fn build_gql_api_client(token: Option<&str>, api_url: String) -> GQLClient {
    let headers = match token {
        Some(token) => {
            let mut headers = std::collections::HashMap::new();
            headers.insert("Authorization".to_string(), token.to_owned());
            headers
        }
        None => Default::default(),
    };

    GQLClient::new_with_config(ClientConfig {
        endpoint: api_url,
        // Slightly high to account for cold starts
        timeout: Some(20),
        headers: Some(headers),
        proxy: None,
    })
}

nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    struct CreateLoginSessionData {
        create_login_session: pub struct CreateLoginSessionPayload {
            pub callback_url: String,
            pub session_id: String,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ConsumeLoginSessionVars {
    session_id: String,
}
nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    struct ConsumeLoginSessionData {
        consume_login_session: pub struct ConsumeLoginSessionPayload {
            pub token: Option<String>
        }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct FetchLocalRunVars {
    pub owner: String,
    pub name: String,
    pub run_id: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RunStatus {
    Completed,
    Failure,
    Pending,
    Processing,
}

// Custom deserializer to convert string values to i64
fn deserialize_i64_from_string<'de, D>(deserializer: D) -> Result<i64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de;
    let s = String::deserialize(deserializer)?;
    s.parse().map_err(de::Error::custom)
}

nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    pub struct ResultIssue {
        pub id: String,
    }
}

impl ResultIssue {
    pub fn is_callgraph_generation_failure(&self) -> bool {
        self.id == "CallgraphGenerationFailure"
    }
}

nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    pub struct FetchLocalRunRun {
        pub id: String,
        pub status: RunStatus,
        pub url: String,
        pub results: Vec<pub struct FetchLocalRunBenchmarkResult {
            pub value: f64,
            pub benchmark: pub struct FetchLocalRunBenchmark {
                pub name: String,
                pub executor: ExecutorName,
            },
            pub result_issues: Vec<ResultIssue>,
            pub valgrind: Option<pub struct ValgrindResult {
                pub time_distribution: Option<pub struct TimeDistribution {
                    pub ir: f64,
                    pub l1m: f64,
                    pub llm: f64,
                    pub sys: f64,
                }>,
            }>,
            pub walltime: Option<pub struct WallTimeResult {
                pub iterations: f64,
                pub stdev: f64,
                pub total_time: f64,
            }>,
            pub memory: Option<pub struct MemoryResult {
                #[serde(deserialize_with = "deserialize_i64_from_string")]
                pub peak_memory: i64,
                #[serde(deserialize_with = "deserialize_i64_from_string")]
                pub total_allocated: i64,
                #[serde(deserialize_with = "deserialize_i64_from_string")]
                pub alloc_calls: i64,
            }>,
        }>,
    }
}

nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    struct FetchLocalRunData {
        repository: struct FetchLocalRunRepository {
            run: FetchLocalRunRun,
        }
    }
}

pub struct FetchLocalRunResponse {
    pub run: FetchLocalRunRun,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CompareRunsVars {
    pub owner: String,
    pub name: String,
    pub base_run_id: String,
    pub head_run_id: String,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub enum ResultComparisonCategory {
    Acknowledged,
    Archived,
    Ignored,
    Improvement,
    New,
    Regression,
    Skipped,
    Untouched,
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
pub enum BenchmarkReportStatus {
    Improvement,
    Missing,
    New,
    NoChange,
    Regression,
}

impl Display for BenchmarkReportStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BenchmarkReportStatus::Improvement => {
                write!(f, "{}", style("Improvement").green().bold())
            }
            BenchmarkReportStatus::Missing => write!(f, "{}", style("Missing").yellow().bold()),
            BenchmarkReportStatus::New => write!(f, "{}", style("New").cyan().bold()),
            BenchmarkReportStatus::NoChange => write!(f, "{}", style("No Change").dim()),
            BenchmarkReportStatus::Regression => write!(f, "{}", style("Regression").red().bold()),
        }
    }
}

nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    pub struct CompareRunsBenchmarkResult {
        pub value: Option<f64>,
        pub base_value: Option<f64>,
        pub change: Option<f64>,
        pub category: ResultComparisonCategory,
        pub status: BenchmarkReportStatus,
        pub benchmark: pub struct CompareRunsBenchmark {
            pub name: String,
            pub executor: ExecutorName,
        },
        pub result: Option<pub struct CompareRunsBenchmarkResultDetail {
            pub result_issues: Vec<ResultIssue>,
        }>,
    }
}

nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    pub struct CompareRunsHeadRun {
        pub id: String,
        pub status: RunStatus,
    }
}

nest! {
    #[derive(Debug, Deserialize, Serialize)]*
    #[serde(rename_all = "camelCase")]*
    struct CompareRunsData {
        repository: struct CompareRunsRepository {
            paginated_compare_runs: pub struct CompareRunsComparison {
                pub impact: Option<f64>,
                pub url: String,
                pub head_run: CompareRunsHeadRun,
                pub result_comparisons: Vec<CompareRunsBenchmarkResult>,
            },
        }
    }
}

pub struct CompareRunsResponse {
    pub comparison: CompareRunsComparison,
}

pub enum CompareRunsOutcome {
    Success(CompareRunsResponse),
    BaseRunNotFound,
    ExecutorMismatch,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GetOrCreateProjectRepositoryVars {
    pub name: String,
}

nest! {
    #[derive(Debug, Deserialize, Serialize, Clone)]*
    #[serde(rename_all = "camelCase")]*
    struct GetOrCreateProjectRepositoryData {
        get_or_create_project_repository: pub struct GetOrCreateProjectRepositoryPayload {
            pub provider: RepositoryProvider,
            pub owner: String,
            pub name: String,
        }
    }
}

nest! {
    #[derive(Debug, Deserialize, Serialize, Clone)]*
    #[serde(rename_all = "camelCase")]*
    pub struct SessionPayload {
        pub user: Option<pub struct SessionUser {
            pub login: String,
            pub provider: RepositoryProvider,
        }>,
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionData {
    session: SessionPayload,
}

/// Outcome of [`CodSpeedAPIClient::session`]. The CLI distinguishes
/// "no/expired token" from any other error so it can render a clear message.
pub enum SessionError {
    /// Token is missing or no longer valid.
    Unauthenticated,
    /// Anything else (network, server error, etc).
    Other(anyhow::Error),
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryOverviewPayload {
    pub owner: String,
    pub name: String,
    pub provider: RepositoryProvider,
    pub has_write_access: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SessionAndRepositoryOverviewVars {
    pub owner: String,
    pub name: String,
    pub provider: Option<RepositoryProvider>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionAndRepositoryOverviewData {
    session: SessionPayload,
    repository_overview: Option<RepositoryOverviewPayload>,
}

/// `extensions` of a `REPOSITORY_REDIRECT` error: the slug the repository is
/// stored under.
#[derive(Deserialize)]
struct RepositoryRedirect {
    owner: String,
    name: String,
}

pub struct SessionAndRepositoryOverview {
    pub session: SessionPayload,
    pub repository_overview: Option<RepositoryOverviewPayload>,
}

/// Outcome of [`CodSpeedAPIClient::session_and_repository_overview`]. A
/// missing repository is folded into the success path (`repository_overview`
/// becomes `None`); only a missing/expired token or a transport-level
/// failure surfaces here.
pub enum SessionAndRepositoryOverviewError {
    Unauthenticated,
    Other(anyhow::Error),
}

impl CodSpeedAPIClient {
    /// Introspect the token currently configured on this client.
    ///
    /// Returns the linked user (when applicable). Used to verify a token's
    /// validity without conflating it with repository-level access checks —
    /// those are done with [`Self::session_and_repository_overview`].
    pub async fn session(&self) -> std::result::Result<SessionPayload, SessionError> {
        let response = self
            .gql_client
            .query_unwrap::<SessionData>(include_str!("queries/Session.gql"))
            .await;
        match response {
            Ok(data) => Ok(data.session),
            Err(err)
                if err.contains_error_code("UNAUTHENTICATED")
                    || err.contains_error_code("UNAUTHORIZED") =>
            {
                Err(SessionError::Unauthenticated)
            }
            Err(err) => Err(SessionError::Other(anyhow!(
                "Failed to validate token: {err}"
            ))),
        }
    }

    /// Validate the token and look up a candidate repository in one
    /// round-trip. Used by `auth status` (with a detected git remote) and
    /// the up-front check in `run`/`exec`.
    ///
    /// A slug in another casing, or the old slug of a moved repository, gets
    /// a `REPOSITORY_REDIRECT` error carrying the stored slug: the lookup is
    /// retried once with it.
    ///
    /// `repositoryOverview` is nullable in the schema, so a missing
    /// repository surfaces as `repository_overview: None` on the success
    /// path. The server still returns a `REPOSITORY_NOT_FOUND` error in
    /// that case to avoid leaking existence info, but the partial-data
    /// payload carries the `session` field — we deserialize it from the
    /// error and treat the call as successful for the session's purposes.
    pub async fn session_and_repository_overview(
        &self,
        mut vars: SessionAndRepositoryOverviewVars,
    ) -> std::result::Result<SessionAndRepositoryOverview, SessionAndRepositoryOverviewError> {
        let mut response = self.query_session_and_repository_overview(&vars).await;
        if let Err(err) = &response
            && let Some(redirect) = err.extensions::<RepositoryRedirect>("REPOSITORY_REDIRECT")
        {
            let redirect = redirect.map_err(|err| {
                SessionAndRepositoryOverviewError::Other(anyhow!(
                    "Failed to deserialize the repository redirect: {err}"
                ))
            })?;
            debug!(
                "Repository {}/{} is stored on CodSpeed as {}/{}",
                vars.owner, vars.name, redirect.owner, redirect.name
            );
            vars.owner = redirect.owner;
            vars.name = redirect.name;
            response = self.query_session_and_repository_overview(&vars).await;
        }
        match response {
            Ok(data) => Ok(SessionAndRepositoryOverview {
                session: data.session,
                repository_overview: data.repository_overview,
            }),
            Err(err)
                if err.contains_error_code("UNAUTHENTICATED")
                    || err.contains_error_code("UNAUTHORIZED") =>
            {
                Err(SessionAndRepositoryOverviewError::Unauthenticated)
            }
            Err(err) if err.contains_error_code("REPOSITORY_NOT_FOUND") => {
                match err.data::<SessionAndRepositoryOverviewData>() {
                    Some(Ok(data)) => Ok(SessionAndRepositoryOverview {
                        session: data.session,
                        repository_overview: None,
                    }),
                    Some(Err(decode_err)) => Err(SessionAndRepositoryOverviewError::Other(
                        anyhow!("Failed to deserialize partial response data: {decode_err}"),
                    )),
                    None => Err(SessionAndRepositoryOverviewError::Other(anyhow!(
                        "Server returned REPOSITORY_NOT_FOUND without partial data: {err}"
                    ))),
                }
            }
            Err(err) => Err(SessionAndRepositoryOverviewError::Other(anyhow!(
                "Failed to validate token and repository: {err}"
            ))),
        }
    }

    async fn query_session_and_repository_overview(
        &self,
        vars: &SessionAndRepositoryOverviewVars,
    ) -> std::result::Result<SessionAndRepositoryOverviewData, GraphQLError> {
        self.gql_client
            .query_with_vars_unwrap::<SessionAndRepositoryOverviewData, _>(
                include_str!("queries/SessionAndRepositoryOverview.gql"),
                vars,
            )
            .await
    }

    pub async fn create_login_session(&self) -> Result<CreateLoginSessionPayload> {
        let response = self
            .unauthenticated_gql_client
            .query_unwrap::<CreateLoginSessionData>(include_str!("queries/CreateLoginSession.gql"))
            .await;
        match response {
            Ok(response) => Ok(response.create_login_session),
            Err(err) => bail!("Failed to create login session: {err}"),
        }
    }

    pub async fn consume_login_session(
        &self,
        session_id: &str,
    ) -> Result<ConsumeLoginSessionPayload> {
        let response = self
            .unauthenticated_gql_client
            .query_with_vars_unwrap::<ConsumeLoginSessionData, ConsumeLoginSessionVars>(
                include_str!("queries/ConsumeLoginSession.gql"),
                ConsumeLoginSessionVars {
                    session_id: session_id.to_string(),
                },
            )
            .await;
        match response {
            Ok(response) => Ok(response.consume_login_session),
            Err(err) => bail!("Failed to use login session: {err}"),
        }
    }

    pub async fn compare_runs(&self, vars: CompareRunsVars) -> Result<CompareRunsOutcome> {
        let response = self
            .gql_client
            .query_with_vars_unwrap::<CompareRunsData, CompareRunsVars>(
                include_str!("queries/CompareRuns.gql"),
                vars,
            )
            .await;
        match response {
            Ok(response) => Ok(CompareRunsOutcome::Success(CompareRunsResponse {
                comparison: response.repository.paginated_compare_runs,
            })),
            Err(err) if err.contains_error_code("UNAUTHENTICATED") => {
                bail!("Your session has expired, please login again using `codspeed auth login`")
            }
            Err(err) if err.contains_error_code("RUN_NOT_FOUND") => {
                Ok(CompareRunsOutcome::BaseRunNotFound)
            }
            Err(err) if err.contains_error_code("NOT_FOUND") => {
                Ok(CompareRunsOutcome::ExecutorMismatch)
            }
            Err(err) => bail!("Failed to compare runs: {err:?}"),
        }
    }

    pub async fn fetch_local_run(&self, vars: FetchLocalRunVars) -> Result<FetchLocalRunResponse> {
        let response = self
            .gql_client
            .query_with_vars_unwrap::<FetchLocalRunData, FetchLocalRunVars>(
                include_str!("queries/FetchLocalRun.gql"),
                vars,
            )
            .await;
        match response {
            Ok(response) => Ok(FetchLocalRunResponse {
                run: response.repository.run,
            }),
            Err(err) if err.contains_error_code("UNAUTHENTICATED") => {
                bail!("Your session has expired, please login again using `codspeed auth login`")
            }
            Err(err) => bail!("Failed to fetch local run: {err}"),
        }
    }

    pub async fn get_or_create_project_repository(
        &self,
        vars: GetOrCreateProjectRepositoryVars,
    ) -> Result<GetOrCreateProjectRepositoryPayload> {
        let response = self
            .gql_client
            .query_with_vars_unwrap::<
                GetOrCreateProjectRepositoryData,
                GetOrCreateProjectRepositoryVars,
            >(
                include_str!("queries/GetOrCreateProjectRepository.gql"),
                vars.clone(),
            )
            .await;
        match response {
            Ok(response) => Ok(response.get_or_create_project_repository),
            Err(err) if err.contains_error_code("UNAUTHENTICATED") => {
                bail!("Your session has expired, please login again using `codspeed auth login`")
            }
            Err(err) => bail!("Failed to get or create project repository: {err}"),
        }
    }
}

impl CodSpeedAPIClient {
    /// Create a test API client for use in tests
    #[cfg(test)]
    pub fn create_test_client() -> Self {
        Self::create_test_client_with_url("http://localhost:8000/graphql".to_owned())
    }

    /// Create a test API client with a custom URL for use in tests
    #[cfg(test)]
    pub fn create_test_client_with_url(api_url: String) -> Self {
        Self::new(Authentication::Tokenless, api_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock_http_server::{self, response};
    use serde_json::{Value, json};

    fn repository_redirect() -> Vec<u8> {
        let body = json!({
            "data": { "session": { "user": null }, "repositoryOverview": null },
            "errors": [{
                "message": "Repository is at PyO3/pyo3",
                "extensions": { "code": "REPOSITORY_REDIRECT", "owner": "PyO3", "name": "pyo3" },
            }],
        });
        response(200, "", body.to_string())
    }

    fn lowercase_slug() -> SessionAndRepositoryOverviewVars {
        SessionAndRepositoryOverviewVars {
            owner: "pyo3".into(),
            name: "pyo3".into(),
            provider: Some(RepositoryProvider::GitHub),
        }
    }

    #[tokio::test]
    async fn follows_a_repository_redirect_to_the_stored_slug() {
        let found = json!({
            "data": {
                "session": { "user": null },
                "repositoryOverview": {
                    "owner": "PyO3",
                    "name": "pyo3",
                    "provider": "GITHUB",
                    "hasWriteAccess": true,
                },
            },
        });
        let (url, requests) = mock_http_server::spawn_scripted(vec![
            repository_redirect(),
            response(200, "", found.to_string()),
        ]);
        let client = CodSpeedAPIClient::create_test_client_with_url(url);

        let Ok(result) = client
            .session_and_repository_overview(lowercase_slug())
            .await
        else {
            panic!("the redirect should be followed");
        };

        let overview = result.repository_overview.unwrap();
        assert_eq!(
            (overview.owner.as_str(), overview.name.as_str()),
            ("PyO3", "pyo3")
        );
        let variables: Vec<Value> = requests
            .try_iter()
            .map(|request| {
                serde_json::from_slice::<Value>(&request.body).unwrap()["variables"].take()
            })
            .collect();
        assert_eq!(
            variables,
            [
                json!({ "owner": "pyo3", "name": "pyo3", "provider": "GITHUB" }),
                json!({ "owner": "PyO3", "name": "pyo3", "provider": "GITHUB" }),
            ]
        );
    }

    #[tokio::test]
    async fn follows_a_single_repository_redirect() {
        let (url, _) =
            mock_http_server::spawn_scripted(vec![repository_redirect(), repository_redirect()]);
        let client = CodSpeedAPIClient::create_test_client_with_url(url);

        let Err(SessionAndRepositoryOverviewError::Other(err)) = client
            .session_and_repository_overview(lowercase_slug())
            .await
        else {
            panic!("a second redirect should fail the lookup");
        };

        assert!(
            err.to_string().contains("Repository is at PyO3/pyo3"),
            "unexpected error: {err}"
        );
    }
}
