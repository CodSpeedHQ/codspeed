use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail, ensure};

pub const NOT_IN_PROJECT: &str =
    "This folder is not an xMas project\nRun codspeed-xmas init, then cd into a project";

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
    pub files: Vec<FileStat>,
}

#[derive(Debug, PartialEq)]
pub struct FileStat {
    /// `git diff --name-status` letter: `M`, `A`, `D`, `R`…
    pub status: char,
    pub path: String,
    /// The source of a rename
    pub old_path: Option<String>,
    pub added: usize,
    pub removed: usize,
    pub binary: bool,
}

impl FileStat {
    /// Every path the change touches: the file, and the source of a rename.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.path.as_str()).chain(self.old_path.as_deref())
    }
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
        // Binary changes are encoded in the patch, so it applies on its own
        let text = diff(&["--binary"])?;
        let mut files = parse_numstat(&diff(&["--numstat", "-z"])?);
        let statuses = parse_statuses(&diff(&["--name-status", "-z"])?);
        for (file, status) in files.iter_mut().zip(statuses) {
            file.status = status;
        }
        Ok(Patch { text, files })
    }
}

/// `git diff --numstat -z` records, with `M` as status until `--name-status` fills it. Counts are
/// `-\t-\t` for binary files. Renames have an empty path field followed by the old and new paths.
fn parse_numstat(numstat: &str) -> Vec<FileStat> {
    let mut files = Vec::new();
    let mut fields = numstat.split('\0');
    while let Some(record) = fields.next() {
        if record.is_empty() {
            continue;
        }
        let mut parts = record.splitn(3, '\t');
        let added: Option<usize> = parts.next().and_then(|n| n.parse().ok());
        let removed = parts.next().and_then(|n| n.parse().ok());
        let path = parts.next().unwrap_or("");
        let (path, old_path) = if path.is_empty() {
            let old = fields.next().unwrap_or("");
            (fields.next().unwrap_or(""), Some(old.to_string()))
        } else {
            (path, None)
        };
        files.push(FileStat {
            status: 'M',
            path: path.to_string(),
            old_path,
            added: added.unwrap_or(0),
            removed: removed.unwrap_or(0),
            binary: added.is_none(),
        });
    }
    files
}

/// One letter per file of `git diff --name-status -z`, in the same order as `--numstat`.
/// Renames and copies (`R100`, `C75`) are followed by two paths instead of one.
fn parse_statuses(name_status: &str) -> Vec<char> {
    let mut statuses = Vec::new();
    let mut fields = name_status.split('\0').filter(|field| !field.is_empty());
    while let Some(status) = fields.next() {
        let letter = status.chars().next().unwrap_or('M');
        let path_count = if matches!(letter, 'R' | 'C') { 2 } else { 1 };
        fields.nth(path_count - 1);
        statuses.push(letter);
    }
    statuses
}

#[cfg(test)]
mod tests {
    use super::{parse_numstat, parse_statuses};

    #[test]
    fn numstat_records() {
        let numstat = "1\t2\tsrc/a.rs\0-\t-\timg.png\0-\t-\t\0old.bin\0new.bin\0";
        let files = parse_numstat(numstat);
        let summary: Vec<_> = files
            .iter()
            .map(|f| {
                (
                    f.path.as_str(),
                    f.old_path.as_deref(),
                    f.added,
                    f.removed,
                    f.binary,
                )
            })
            .collect();
        assert_eq!(
            summary,
            [
                ("src/a.rs", None, 1, 2, false),
                ("img.png", None, 0, 0, true),
                ("new.bin", Some("old.bin"), 0, 0, true),
            ]
        );
    }

    #[test]
    fn name_status_letters() {
        let name_status = "M\0src/a.rs\0R087\0old.rs\0new.rs\0A\0added.rs\0D\0gone.rs\0";
        assert_eq!(parse_statuses(name_status), ['M', 'R', 'A', 'D']);
    }
}
