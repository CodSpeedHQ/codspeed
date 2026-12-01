use std::fs;
use std::path::Path;

use codspeed_xmas::git::{NOT_IN_PROJECT, Project, git};
use tempfile::TempDir;

fn run(dir: &Path, args: &[&str]) -> String {
    git(dir, args).expect("git failed")
}

/// A project repo with one base commit and the codspeed-xmas config set.
fn setup() -> TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    run(dir, &["init", "--quiet", "-b", "main"]);
    run(dir, &["config", "user.name", "Test"]);
    run(dir, &["config", "user.email", "test@example.com"]);
    run(dir, &["config", "commit.gpgsign", "false"]);
    fs::write(dir.join(".gitignore"), "target/\n").unwrap();
    fs::write(dir.join("committed.txt"), "base\n").unwrap();
    fs::write(dir.join("staged.txt"), "base\n").unwrap();
    fs::write(dir.join("unstaged.txt"), "base\n").unwrap();
    fs::write(dir.join("deleted.txt"), "base\n").unwrap();
    run(dir, &["add", "-A"]);
    run(dir, &["commit", "--quiet", "-m", "base"]);
    let base = run(dir, &["rev-parse", "HEAD"]);
    run(dir, &["config", "codspeed-xmas.project", "demo"]);
    run(dir, &["config", "codspeed-xmas.baseCommit", base.trim()]);
    tmp
}

#[test]
fn empty_when_nothing_changed() {
    let tmp = setup();
    let patch = Project::detect(tmp.path()).unwrap().patch().unwrap();
    assert_eq!(patch.text, "");
    assert!(patch.files.is_empty());
}

#[test]
fn includes_every_change_and_keeps_the_real_index() {
    let tmp = setup();
    let dir = tmp.path();
    fs::write(dir.join("committed.txt"), "committed change\n").unwrap();
    run(dir, &["commit", "--quiet", "-am", "change"]);
    fs::write(dir.join("staged.txt"), "staged change\n").unwrap();
    run(dir, &["add", "staged.txt"]);
    fs::write(dir.join("unstaged.txt"), "unstaged change\n").unwrap();
    fs::write(dir.join("untracked.txt"), "untracked\n").unwrap();
    fs::remove_file(dir.join("deleted.txt")).unwrap();
    fs::create_dir(dir.join("target")).unwrap();
    fs::write(dir.join("target/ignored.txt"), "ignored\n").unwrap();

    let index = dir.join(".git/index");
    let index_before = fs::read(&index).unwrap();
    let status_before = run(dir, &["status", "--porcelain"]);

    let project = Project::detect(&dir.join("target")).unwrap();
    assert_eq!(project.slug, "demo");
    let patch = project.patch().unwrap();

    for expected in [
        "+committed change",
        "+staged change",
        "+unstaged change",
        "diff --git a/untracked.txt b/untracked.txt",
        "deleted file mode",
        "diff --git a/deleted.txt b/deleted.txt",
    ] {
        assert!(
            patch.text.contains(expected),
            "missing {expected:?} in:\n{}",
            patch.text
        );
    }
    assert!(!patch.text.contains("ignored"));
    assert!(patch.files.iter().all(|file| !file.binary));

    assert_eq!(fs::read(&index).unwrap(), index_before);
    assert_eq!(run(dir, &["status", "--porcelain"]), status_before);
}

#[test]
fn binary_files_are_encoded_in_the_patch() {
    let tmp = setup();
    let dir = tmp.path();
    let bytes = [0u8, 159, 146, 150, 0, 1, 2];
    fs::write(dir.join("image.bin"), bytes).unwrap();
    fs::write(dir.join("text.txt"), "text\n").unwrap();
    let patch = Project::detect(dir).unwrap().patch().unwrap();
    let binary: Vec<&str> = patch
        .files
        .iter()
        .filter(|file| file.binary)
        .map(|file| file.path.as_str())
        .collect();
    assert_eq!(binary, ["image.bin"]);

    // The patch alone recreates the file on a clean checkout of the base commit
    fs::remove_file(dir.join("image.bin")).unwrap();
    fs::remove_file(dir.join("text.txt")).unwrap();
    let patch_path = dir.join("changes.patch");
    fs::write(&patch_path, &patch.text).unwrap();
    run(dir, &["apply", patch_path.to_str().unwrap()]);
    assert_eq!(fs::read(dir.join("image.bin")).unwrap(), bytes);
}

#[test]
fn textconv_filters_do_not_rewrite_the_patch() {
    let tmp = setup();
    let dir = tmp.path();
    fs::write(dir.join(".git/info/attributes"), "*.txt diff=upper\n").unwrap();
    run(dir, &["config", "diff.upper.textconv", "tr a-z A-Z <"]);
    fs::write(dir.join("committed.txt"), "changed\n").unwrap();

    let patch = Project::detect(dir).unwrap().patch().unwrap();
    assert!(patch.text.contains("+changed\n"), "{}", patch.text);
}

#[test]
fn outside_a_project() {
    let tmp = tempfile::tempdir().unwrap();
    let err = Project::detect(tmp.path()).unwrap_err();
    assert_eq!(err.to_string(), NOT_IN_PROJECT);

    run(tmp.path(), &["init", "--quiet"]);
    let err = Project::detect(tmp.path()).unwrap_err();
    assert_eq!(err.to_string(), NOT_IN_PROJECT);
}
