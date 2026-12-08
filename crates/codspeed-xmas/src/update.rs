//! Tells participants to update when a newer release is out.

use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use semver::Version;

use crate::api::Api;
use crate::ui;

/// How long a finished command still waits for the check, so that a slow network doesn't hold it up.
const GRACE: Duration = Duration::from_secs(1);

struct Update {
    latest: String,
    install_command: String,
}

pub struct UpdateCheck(Receiver<Option<Update>>);

impl UpdateCheck {
    /// Asks the backend for the latest release in the background, while the command runs.
    pub fn start() -> UpdateCheck {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(check());
        });
        UpdateCheck(receiver)
    }

    /// Prints the update notice and a blank line, on stderr to keep it out of piped output. Silent when the
    /// check failed. Returns whether it printed.
    pub fn report(self) -> bool {
        let Ok(Some(update)) = self.0.recv_timeout(GRACE) else {
            return false;
        };
        eprintln!(
            "  {} {} is out, you have {}. Please update:",
            ui::YELLOW.for_stderr().apply_to("!"),
            ui::BOLD
                .for_stderr()
                .apply_to(format!("codspeed-xmas {}", update.latest)),
            env!("CARGO_PKG_VERSION")
        );
        eprintln!(
            "    {}",
            ui::BOLD.for_stderr().apply_to(update.install_command)
        );
        eprintln!();
        true
    }
}

fn check() -> Option<Update> {
    let api = Api::new().ok()?;
    let latest = api.latest_cli_version().ok()?;
    is_newer(&latest, env!("CARGO_PKG_VERSION")).then(|| Update {
        latest,
        install_command: api.install_command(),
    })
}

fn is_newer(latest: &str, current: &str) -> bool {
    match (Version::parse(latest), Version::parse(current)) {
        (Ok(latest), Ok(current)) => latest > current,
        _ => false,
    }
}
