use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::api::Api;
use crate::ui::{self, BLUE, BOLD, DIM, MUTED};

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
    println!();
    ui::warning(BOLD.apply_to("Sign in to CodSpeed to continue"));
    println!(
        "  {} {}",
        MUTED.apply_to("Your browser opens on:"),
        BLUE.apply_to(&login_url)
    );
    println!();
    let _ = open::that(&login_url);

    let spinner = ui::spinner(format!(
        "Waiting for you in the browser  {}",
        DIM.apply_to("ctrl+c to cancel")
    ));
    let start = Instant::now();
    let token = loop {
        if start.elapsed() > LOGIN_SESSION_MAX_DURATION {
            spinner.finish_and_clear();
            bail!("Login session expired, please try again");
        }
        std::thread::sleep(POLL_INTERVAL);
        match api.consume_login_session(&session_id) {
            Ok(Some(token)) => break token,
            Ok(None) => {}
            Err(error) => {
                spinner.finish_and_clear();
                return Err(error);
            }
        }
    };
    spinner.finish_and_clear();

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
