use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::api::Api;
use crate::cody::Waiting;
use crate::ui::{self, BLUE, BOLD, DIM, MUTED};

const POLL_INTERVAL: Duration = Duration::from_secs(5);
const LOGIN_SESSION_MAX_DURATION: Duration = Duration::from_secs(5 * 60);
const CODY_DELAY: Duration = Duration::from_secs(1);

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
/// `purpose` completes "Sign in to …", e.g. "submit".
pub fn ensure_token(api: &Api, purpose: &str) -> Result<String> {
    if let Some(token) = load_token()?
        && api.session(&token)?.is_some()
    {
        return Ok(token);
    }

    let session_id = api.create_login_session()?;
    let login_url = api.login_page_url(&session_id);
    println!();
    ui::warning(format!(
        "{}  {}",
        BOLD.apply_to(format!("Sign in to {purpose}")),
        DIM.apply_to("the command resumes right after")
    ));
    println!(
        "  {} {}",
        MUTED.apply_to("Your browser opens on"),
        BLUE.apply_to(&login_url)
    );

    let waiting = Waiting::start("Waiting for you to authorize in the browser");
    if matches!(waiting, Waiting::Drawing { .. }) {
        // Let Cody show before the browser takes the focus
        std::thread::sleep(CODY_DELAY);
    }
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
    waiting.finish();
    println!();

    let Some(user) = api.session(&token)? else {
        bail!("Login failed: CodSpeed returned an invalid token, please try again");
    };
    save_token(&token)?;
    ui::success(format!(
        "Signed in as {} {}",
        BOLD.apply_to(format!("@{}", user.login)),
        DIM.apply_to(format!("({})", provider_name(&user.provider)))
    ));
    Ok(token)
}
