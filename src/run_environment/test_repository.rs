use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

/// Creates a repository in `dir` with one commit on `main` and an `origin` remote, and returns
/// the commit hash. `object_format` is `sha1` or `sha256`.
pub fn create_git_repo(dir: &Path, object_format: &str, remote_url: &str) -> String {
    let object_format = format!("--object-format={object_format}");
    git(dir, &["init", "-b", "main", &object_format]);
    git(dir, &["config", "user.email", "test@test.com"]);
    git(dir, &["config", "user.name", "Test"]);
    git(dir, &["remote", "add", "origin", remote_url]);
    git(dir, &["commit", "--allow-empty", "-m", "init"]);
    git(dir, &["rev-parse", "HEAD"])
}

/// Detaches HEAD, as `actions/checkout` does on pull requests.
pub fn detach_head(dir: &Path) {
    git(dir, &["checkout", "--detach"]);
}
