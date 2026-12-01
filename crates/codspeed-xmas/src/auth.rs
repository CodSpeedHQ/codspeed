use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::api::Api;

const POLL_INTERVAL: Duration = Duration::from_secs(5);
const LOGIN_SESSION_MAX_DURATION: Duration = Duration::from_secs(5 * 60);

#[derive(Default, Serialize, Deserialize)]
struct Config {
    token: Option<String>,
}

fn config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir().context("Could not find the user's config directory")?;
    Ok(dir.join("codspeed-xmas").join("config.json"))
}

fn load_token() -> Result<Option<String>> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    let config: Config = serde_json::from_str(&content).unwrap_or_default();
    Ok(config.token)
}

fn save_token(token: &str) -> Result<()> {
    let path = config_path()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("Failed to create {}", dir.display()))?;
    }
    let config = Config {
        token: Some(token.to_string()),
    };
    std::fs::write(&path, serde_json::to_string_pretty(&config)?)
        .with_context(|| format!("Failed to write {}", path.display()))
}

fn provider_name(provider: &str) -> &str {
    match provider {
        "GITHUB" => "GitHub",
        "GITLAB" => "GitLab",
        "SANDBOX" => "Sandbox",
        "PROJECT" => "Project",
        other => other,
    }
}

/// Returns a valid token, running the browser login flow when the stored one is missing or invalid.
pub fn ensure_token(api: &Api) -> Result<String> {
    if let Some(token) = load_token()?
        && api.session(&token)?.is_some()
    {
        return Ok(token);
    }

    let session_id = api.create_login_session()?;
    let login_url = api.login_page_url(&session_id);
    println!("Opening your browser to log in to CodSpeed: {login_url}");
    let _ = open::that(&login_url);

    let start = Instant::now();
    let token = loop {
        if start.elapsed() > LOGIN_SESSION_MAX_DURATION {
            bail!("Login session expired, please try again");
        }
        std::thread::sleep(POLL_INTERVAL);
        if let Some(token) = api.consume_login_session(&session_id)? {
            break token;
        }
    };

    let Some(user) = api.session(&token)? else {
        bail!("Login failed: CodSpeed returned an invalid token, please try again");
    };
    save_token(&token)?;
    println!(
        "Logged in as {} ({})",
        user.login,
        provider_name(&user.provider)
    );
    Ok(token)
}
