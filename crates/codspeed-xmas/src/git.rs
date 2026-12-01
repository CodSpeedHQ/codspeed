use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

pub const NOT_IN_PROJECT: &str =
    "Not in a codspeed-xmas project: run codspeed-xmas init, then cd into a project";

/// Fails early with a clear message when the `git` binary is not available.
pub fn ensure_git() -> Result<()> {
    match Command::new("git").arg("--version").output() {
        Ok(output) if output.status.success() => Ok(()),
        _ => {
            bail!("git is required but was not found: install git and make sure it is on your PATH")
        }
    }
}

/// Runs git in `dir` and returns its stdout.
pub fn git(dir: &Path, args: &[&str]) -> Result<String> {
    git_with_env(dir, args, &[])
}

fn git_with_env(dir: &Path, args: &[&str], env: &[(&str, &Path)]) -> Result<String> {
    let mut command = Command::new("git");
    command.current_dir(dir).args(args);
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command
        .output()
        .with_context(|| format!("Failed to run git {}", args.join(" ")))?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    );
    String::from_utf8(output.stdout)
        .with_context(|| format!("git {} printed invalid UTF-8", args.join(" ")))
}

#[derive(Debug)]
pub struct Project {
    pub root: PathBuf,
    pub git_dir: PathBuf,
    pub slug: String,
    pub base_commit: String,
}

#[derive(Debug)]
pub struct Patch {
    pub text: String,
    pub binary_paths: Vec<String>,
}

impl Project {
    /// Finds the codspeed-xmas project containing `dir`.
    pub fn detect(dir: &Path) -> Result<Project> {
        let Ok(out) = git(dir, &["rev-parse", "--show-toplevel", "--absolute-git-dir"]) else {
            bail!(NOT_IN_PROJECT);
        };
        let mut lines = out.lines();
        let (Some(root), Some(git_dir)) = (lines.next(), lines.next()) else {
            bail!(NOT_IN_PROJECT);
        };
        let root = PathBuf::from(root);
        let config = |key: &str| {
            git(&root, &["config", "--local", "--get", key])
                .ok()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        };
        let (Some(slug), Some(base_commit)) = (
            config("codspeed-xmas.project"),
            config("codspeed-xmas.baseCommit"),
        ) else {
            bail!(NOT_IN_PROJECT);
        };
        Ok(Project {
            git_dir: PathBuf::from(git_dir),
            root,
            slug,
            base_commit,
        })
    }

    /// The repo as it is on disk (gitignored files excluded) against the base commit,
    /// computed on a copy of the index so the real one is never modified.
    pub fn patch(&self) -> Result<Patch> {
        let real_index = self
            .root
            .join(git(&self.root, &["rev-parse", "--git-path", "index"])?.trim());
        let tmp_dir = tempfile::tempdir().context("Failed to create a temporary directory")?;
        let tmp_index = tmp_dir.path().join("index");
        if real_index.exists() {
            std::fs::copy(&real_index, &tmp_index).context("Failed to copy the git index")?;
        }
        let env = [("GIT_INDEX_FILE", tmp_index.as_path())];

        git_with_env(&self.root, &["add", "-A"], &env)?;
        let diff = |extra: &[&str]| {
            let mut args = vec![
                "diff",
                "--cached",
                "-M",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                "--src-prefix=a/",
                "--dst-prefix=b/",
            ];
            args.extend_from_slice(extra);
            args.push(&self.base_commit);
            git_with_env(&self.root, &args, &env)
        };
        let text = diff(&[])?;
        let numstat = diff(&["--numstat", "-z"])?;
        Ok(Patch {
            text,
            binary_paths: parse_binary_paths(&numstat),
        })
    }
}

/// Binary entries of `git diff --numstat -z` start with `-\t-\t`. Renames have an empty
/// path field followed by the old and new paths.
fn parse_binary_paths(numstat: &str) -> Vec<String> {
    let mut paths = Vec::new();
    let mut fields = numstat.split('\0');
    while let Some(record) = fields.next() {
        if record.is_empty() {
            continue;
        }
        let mut parts = record.splitn(3, '\t');
        let (added, path) = (parts.next(), parts.nth(1).unwrap_or(""));
        let path = if path.is_empty() {
            fields.next();
            fields.next().unwrap_or("")
        } else {
            path
        };
        if added == Some("-") {
            paths.push(path.to_string());
        }
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::parse_binary_paths;

    #[test]
    fn binary_paths_from_numstat() {
        let numstat = "1\t2\tsrc/a.rs\0-\t-\timg.png\0-\t-\t\0old.bin\0new.bin\0";
        assert_eq!(parse_binary_paths(numstat), ["img.png", "new.bin"]);
    }
}
