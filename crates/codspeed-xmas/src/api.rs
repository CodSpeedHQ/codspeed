use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::{Method, StatusCode};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub const MAX_PATCH_BYTES: usize = 4 * 1024 * 1024;
/// API calls only: the client has no timeout, so that project downloads can take their time.
const API_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Deserialize)]
pub struct User {
    pub login: String,
    pub provider: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInfo {
    pub slug: String,
    /// Upstream repository, `<owner>/<name>`. Absent from backends that predate it.
    #[serde(default)]
    pub repo: Option<String>,
    pub description: String,
    pub base_commit: String,
    /// Globs of the paths a submission may touch
    pub allowed_paths: Vec<String>,
    pub how_to_run: String,
    /// GitHub's name of the main language, `Rust`. Absent from backends that predate it.
    #[serde(default)]
    pub language: Option<String>,
    /// What invalidated submissions did that is not allowed. Absent from backends that predate it.
    #[serde(default)]
    pub forbidden: Vec<Forbidden>,
}

#[derive(Debug, Deserialize)]
pub struct Forbidden {
    pub text: String,
    /// Day it was ruled, `2026-12-08`
    pub since: String,
}

impl ProjectInfo {
    /// `owner/name` when the backend knows the repository, the slug otherwise.
    pub fn display_name(&self) -> &str {
        self.repo.as_deref().unwrap_or(&self.slug)
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Submission {
    pub submission_id: String,
    pub created_at: String,
    pub status: String,
    /// The rule an invalidated submission broke, when its invalidation cites one.
    #[serde(default)]
    pub ruling: Option<String>,
    /// Speedup over the baseline; none until the results record it.
    #[serde(default)]
    pub score: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SubmissionCreated {
    submission_id: String,
}

#[derive(Debug, Default, Deserialize)]
struct ErrorBody {
    error: Option<String>,
    #[serde(default)]
    paths: Vec<String>,
    detail: Option<String>,
}

pub enum SubmitError {
    PathsNotAllowed(Vec<String>),
    DoesNotApply(String),
    Other(String),
}

pub struct Api {
    http: Client,
    gql_url: String,
    xmas_url: String,
    protection_bypass: Option<String>,
}

impl Api {
    pub fn new() -> Result<Api> {
        let http = Client::builder()
            .user_agent(concat!("codspeed-xmas/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(30))
            .timeout(None)
            .build()
            .context("Failed to create the HTTP client")?;
        let env_or = |key: &str, default: &str| std::env::var(key).unwrap_or(default.to_string());
        Ok(Api {
            http,
            gql_url: env_or("CODSPEED_API_URL", "https://gql.codspeed.io/"),
            xmas_url: env_or("CODSPEED_XMAS_API_URL", "https://xmas.codspeed.io")
                .trim_end_matches('/')
                .to_string(),
            protection_bypass: std::env::var("VERCEL_AUTOMATION_BYPASS_SECRET").ok(),
        })
    }

    /// Returns `Ok(None)` when CodSpeed refuses the token: it answers UNAUTHORIZED on `session` to a token it
    /// doesn't accept.
    fn graphql(&self, query: &str, variables: Value, token: Option<&str>) -> Result<Option<Value>> {
        let mut request = self
            .http
            .post(&self.gql_url)
            .timeout(API_TIMEOUT)
            .json(&json!({ "query": query, "variables": variables }));
        if let Some(token) = token {
            request = request.header("Authorization", token);
        }
        let response = request.send().context("Failed to reach CodSpeed")?;
        if response.status() == StatusCode::UNAUTHORIZED {
            return Ok(None);
        }
        let status = response.status();
        let body: Value = response
            .json()
            .with_context(|| format!("Invalid response from CodSpeed (HTTP {status})"))?;
        if let Some(errors) = body["errors"].as_array().filter(|e| !e.is_empty()) {
            if errors.iter().any(|e| {
                matches!(
                    e["extensions"]["code"].as_str(),
                    Some("UNAUTHENTICATED" | "UNAUTHORIZED")
                )
            }) {
                return Ok(None);
            }
            let messages: Vec<&str> = errors
                .iter()
                .filter_map(|e| e["message"].as_str())
                .collect();
            bail!("CodSpeed API error: {}", messages.join(", "));
        }
        Ok(Some(body["data"].clone()))
    }

    pub fn session(&self, token: &str) -> Result<Option<User>> {
        let data = self.graphql(
            "query Session { session { user { login provider } } }",
            json!({}),
            Some(token),
        )?;
        match data.map(|d| d["session"]["user"].clone()) {
            Some(user) if !user.is_null() => Ok(Some(
                serde_json::from_value(user).context("Invalid session from CodSpeed")?,
            )),
            _ => Ok(None),
        }
    }

    /// Starts a CodSpeed login session and returns its id.
    pub fn create_login_session(&self) -> Result<String> {
        let data = self
            .graphql(
                "mutation CreateLoginSession { createLoginSession { sessionId } }",
                json!({}),
                None,
            )?
            .context("CodSpeed refused to create a login session")?;
        data["createLoginSession"]["sessionId"]
            .as_str()
            .map(str::to_string)
            .context("Invalid login session from CodSpeed")
    }

    /// The xmas login page, which hands the session to CodSpeed to sign in and authorize this CLI.
    pub fn login_page_url(&self, session_id: &str) -> String {
        format!("{}/login?request={session_id}", self.xmas_url)
    }

    /// The project's page on the site.
    pub fn project_page_url(&self, slug: &str) -> String {
        format!("{}/projects/{slug}", self.xmas_url)
    }

    pub fn consume_login_session(&self, session_id: &str) -> Result<Option<String>> {
        let data = self
            .graphql(
                "mutation ConsumeLoginSession($sessionId: String!) { consumeLoginSession(sessionId: $sessionId) { token } }",
                json!({ "sessionId": session_id }),
                None,
            )?
            .context("CodSpeed refused the login session")?;
        Ok(data["consumeLoginSession"]["token"]
            .as_str()
            .map(str::to_string))
    }

    /// Request to the xmas backend. `VERCEL_AUTOMATION_BYPASS_SECRET` gets it through Vercel's
    /// deployment protection on preview deployments.
    fn xmas_request(&self, method: Method, path: &str, token: &str) -> RequestBuilder {
        self.xmas_public_request(method, path).bearer_auth(token)
    }

    fn xmas_public_request(&self, method: Method, path: &str) -> RequestBuilder {
        let mut request = self
            .http
            .request(method, format!("{}{path}", self.xmas_url))
            .timeout(API_TIMEOUT);
        if let Some(secret) = &self.protection_bypass {
            request = request.header("x-vercel-protection-bypass", secret);
        }
        request
    }

    /// Version of the newest CLI release.
    pub fn latest_cli_version(&self) -> Result<String> {
        #[derive(Deserialize)]
        struct Latest {
            version: String,
        }
        let latest: Latest = self
            .xmas_public_request(Method::GET, "/api/cli/latest")
            .send()
            .and_then(Response::error_for_status)
            .context("Failed to reach the xmas backend")?
            .json()
            .context("Invalid response from the xmas backend")?;
        Ok(latest.version)
    }

    /// The command that installs the latest release over this one.
    pub fn install_command(&self) -> String {
        if cfg!(windows) {
            format!(
                "powershell -ExecutionPolicy Bypass -c \"irm {}/install.ps1 | iex\"",
                self.xmas_url
            )
        } else {
            format!("curl -fsSL {}/install.sh | sh", self.xmas_url)
        }
    }

    fn xmas_get<T: DeserializeOwned>(&self, token: &str, path: &str) -> Result<T> {
        let response = self
            .xmas_request(Method::GET, path, token)
            .send()
            .context("Failed to reach the xmas backend")?;
        let status = response.status();
        if !status.is_success() {
            let body: ErrorBody = response.json().unwrap_or_default();
            bail!(
                "xmas backend error: {}",
                body.error.unwrap_or_else(|| status.to_string())
            );
        }
        response
            .json()
            .context("Invalid response from the xmas backend")
    }

    pub fn projects(&self, token: &str) -> Result<Vec<ProjectInfo>> {
        self.xmas_get(token, "/api/projects")
    }

    pub fn bundle_url(&self, token: &str, slug: &str) -> Result<String> {
        #[derive(Deserialize)]
        struct Bundle {
            url: String,
        }
        let bundle: Bundle = self.xmas_get(token, &format!("/api/projects/{slug}/bundle"))?;
        Ok(bundle.url)
    }

    pub fn submissions(&self, token: &str, slug: &str) -> Result<Vec<Submission>> {
        self.xmas_get(token, &format!("/api/projects/{slug}/submissions"))
    }

    pub fn download(&self, url: &str, dest: &mut std::fs::File) -> Result<()> {
        let mut response = self
            .http
            .get(url)
            .send()
            .and_then(Response::error_for_status)
            .context("Failed to download the project")?;
        response
            .copy_to(dest)
            .context("Failed to download the project")?;
        Ok(())
    }

    pub fn submit(
        &self,
        token: &str,
        slug: &str,
        patch: String,
    ) -> std::result::Result<String, SubmitError> {
        let response = self
            .xmas_request(
                Method::POST,
                &format!("/api/projects/{slug}/submissions"),
                token,
            )
            .header("Content-Type", "text/x-diff")
            .body(patch)
            .send()
            .map_err(|e| SubmitError::Other(e.to_string()))?;
        let status = response.status();
        if status == StatusCode::CREATED {
            let created: SubmissionCreated = response
                .json()
                .map_err(|e| SubmitError::Other(e.to_string()))?;
            return Ok(created.submission_id);
        }
        let body: ErrorBody = response.json().unwrap_or_default();
        Err(match body.error.as_deref() {
            Some("PATHS_NOT_ALLOWED") => SubmitError::PathsNotAllowed(body.paths),
            Some("PATCH_DOES_NOT_APPLY") => {
                SubmitError::DoesNotApply(body.detail.unwrap_or_default())
            }
            Some(code) => SubmitError::Other(code.to_string()),
            None => SubmitError::Other(status.to_string()),
        })
    }
}
