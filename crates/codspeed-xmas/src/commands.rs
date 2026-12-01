use std::io::IsTerminal;
use std::path::Path;

use anyhow::{Context, Result, bail};
use dialoguer::{Confirm, MultiSelect};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};

use crate::api::{Api, MAX_PATCH_BYTES, ProjectInfo, Submission, SubmitError};
use crate::auth::ensure_token;
use crate::git::{Patch, Project, ensure_git, git};
use crate::ui::{self, BLUE, BOLD, DIM, GREEN, MUTED, RED};

pub fn init(names: Vec<String>) -> Result<()> {
    ensure_git()?;
    let api = Api::new()?;
    let token = ensure_token(&api)?;
    let projects = api.projects(&token)?;
    if projects.is_empty() {
        bail!("No projects are available yet");
    }

    let selected: Vec<&ProjectInfo> = if names.is_empty() {
        if !std::io::stdin().is_terminal() {
            bail!("No project given: pass the projects, e.g. codspeed-xmas init <PROJECT>...");
        }
        let width = projects
            .iter()
            .map(|p| display_name(p).chars().count())
            .max()
            .unwrap_or(0);
        let items: Vec<String> = projects
            .iter()
            .map(|p| {
                format!(
                    "{}  {}",
                    BLUE.for_stderr()
                        .apply_to(format!("{:<width$}", display_name(p))),
                    MUTED.for_stderr().apply_to(&p.description)
                )
            })
            .collect();
        let indexes = MultiSelect::with_theme(&ui::prompt_theme())
            .with_prompt("Pick projects (space to toggle, enter to confirm)")
            .items(&items)
            .interact()
            .context("Project selection failed")?;
        indexes.into_iter().map(|i| &projects[i]).collect()
    } else {
        names
            .iter()
            .map(|name| {
                projects
                    .iter()
                    .find(|p| &p.slug == name || p.repo.as_ref() == Some(name))
                    .with_context(|| {
                        let available: Vec<&str> =
                            projects.iter().map(|p| p.slug.as_str()).collect();
                        format!(
                            "Unknown project {name}, available projects: {}",
                            available.join(", ")
                        )
                    })
            })
            .collect::<Result<_>>()?
    };

    let cwd = std::env::current_dir().context("Failed to read the current directory")?;
    for project in selected {
        println!();
        create_project(&api, &token, &cwd, project)?;
    }
    println!();
    Ok(())
}

/// `owner/name` when the backend knows the repository, the slug otherwise.
fn display_name(project: &ProjectInfo) -> &str {
    project.repo.as_deref().unwrap_or(&project.slug)
}

fn short_commit(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}

fn create_project(api: &Api, token: &str, cwd: &Path, project: &ProjectInfo) -> Result<()> {
    let slug = &project.slug;
    let dest = cwd.join(slug);
    if dest.exists() {
        ui::warning(format!(
            "{} already exists, skipped",
            BOLD.apply_to(format!("./{slug}"))
        ));
        return Ok(());
    }

    let name = display_name(project);
    let spinner = ui::spinner(format!("Downloading {}…", BLUE.apply_to(name)));
    let url = api.bundle_url(token, slug)?;
    let mut bundle = tempfile::Builder::new()
        .suffix(".bundle")
        .tempfile()
        .context("Failed to create a temporary file")?;
    api.download(&url, bundle.as_file_mut())?;
    spinner.finish_and_clear();
    ui::success(format!(
        "Downloaded {}  {}",
        BLUE.apply_to(name),
        DIM.apply_to(format!("frozen at {}", short_commit(&project.base_commit)))
    ));

    let bundle_path = bundle.path().to_str().context("Invalid temporary path")?;
    git(cwd, &["clone", "--quiet", bundle_path, slug])?;
    git(&dest, &["remote", "remove", "origin"])?;
    git(&dest, &["config", "codspeed-xmas.project", slug])?;
    git(
        &dest,
        &["config", "codspeed-xmas.baseCommit", &project.base_commit],
    )?;
    ui::success(format!(
        "Private copy ready in {}",
        BOLD.apply_to(format!("./{slug}"))
    ));
    println!();
    print_guide(project);
    ui::next(format!("cd {slug}"), "and make it faster");
    Ok(())
}

/// What a participant needs to work on a project: what to change, how to measure it, how to submit.
fn print_guide(project: &ProjectInfo) {
    println!("  {}", BOLD.apply_to("You can change"));
    for glob in &project.allowed_paths {
        println!("    {glob}");
    }
    println!(
        "  {}",
        MUTED.apply_to("A submission that touches any other file is refused.")
    );
    println!();
    println!("  {}", BOLD.apply_to("Run the benchmarks"));
    for line in project.how_to_run.lines() {
        println!("    {line}");
    }
    println!();
    println!("  {}", BOLD.apply_to("Submit"));
    for (command, hint) in [
        ("codspeed-xmas diff", "review what will be sent"),
        ("codspeed-xmas submit", "send it to be measured on CodSpeed"),
        ("codspeed-xmas submissions", "follow your results"),
    ] {
        println!("    {command:<26}  {}", DIM.apply_to(hint));
    }
    println!();
    println!(
        "  {}",
        DIM.apply_to("codspeed-xmas guide prints this again from inside the project.")
    );
}

pub fn guide() -> Result<()> {
    let project = current_project()?;
    let api = Api::new()?;
    let token = ensure_token(&api)?;
    let projects = api.projects(&token)?;
    let info = project_info(&projects, &project.slug)?;
    println!();
    ui::header(display_name(info));
    println!();
    print_guide(info);
    println!();
    Ok(())
}

fn project_info<'a>(projects: &'a [ProjectInfo], slug: &str) -> Result<&'a ProjectInfo> {
    projects
        .iter()
        .find(|p| p.slug == slug)
        .with_context(|| format!("The {slug} project is no longer available"))
}

/// Same matching as the backend's picomatch with `dot: true`: `*` stays within a path segment,
/// `**` crosses them, dotfiles match.
fn allowed_matcher(globs: &[String]) -> Result<GlobSet> {
    let mut builder = GlobSetBuilder::new();
    for glob in globs {
        let glob = GlobBuilder::new(glob)
            .literal_separator(true)
            .build()
            .with_context(|| format!("Invalid allowed path {glob}"))?;
        builder.add(glob);
    }
    builder.build().context("Invalid allowed paths")
}

fn current_project() -> Result<Project> {
    ensure_git()?;
    let cwd = std::env::current_dir().context("Failed to read the current directory")?;
    Project::detect(&cwd)
}

pub fn diff() -> Result<()> {
    let project = current_project()?;
    let patch = project.patch()?;
    // Piped output stays a plain patch, e.g. for `codspeed-xmas diff > changes.patch`
    if !std::io::stdout().is_terminal() {
        if patch.text.is_empty() {
            println!("No changes against the base commit");
        } else {
            print!("{}", patch.text);
        }
        return Ok(());
    }

    println!();
    if patch.text.is_empty() {
        println!("  {}", MUTED.apply_to("No changes against the base commit"));
        println!();
        return Ok(());
    }
    println!(
        "  {}  {}",
        ui::totals(&patch.files),
        DIM.apply_to(format!("against {}", short_commit(&project.base_commit)))
    );
    println!();
    ui::print_files(&patch.files, &[]);
    println!();
    ui::print_patch(&patch.text);
    ui::next("codspeed-xmas submit", "send these changes");
    println!();
    Ok(())
}

pub fn submit() -> Result<()> {
    let project = current_project()?;
    let patch = project.patch()?;
    if patch.text.is_empty() {
        bail!("Nothing to submit: no changes against the base commit");
    }

    let api = Api::new()?;
    let token = ensure_token(&api)?;
    let projects = api.projects(&token)?;
    let info = project_info(&projects, &project.slug)?;
    let allowed = allowed_matcher(&info.allowed_paths)?;
    let outside: Vec<&str> = patch
        .files
        .iter()
        .flat_map(|file| file.paths())
        .filter(|path| !allowed.is_match(path))
        .collect();

    println!();
    println!(
        "  {} {}  {}",
        BOLD.apply_to("Ready to submit"),
        BLUE.apply_to(&project.slug),
        DIM.apply_to(format!("against {}", short_commit(&project.base_commit)))
    );
    println!();
    ui::print_files(&patch.files, &outside);
    println!();
    println!(
        "  {} {}",
        ui::totals(&patch.files),
        DIM.apply_to(format!("· {}", ui::size(patch.text.len())))
    );
    println!();

    if !outside.is_empty() {
        let noun = if outside.len() == 1 {
            "1 file is"
        } else {
            &format!("{} files are", outside.len())
        };
        bail!(
            "{noun} outside what you can change\nRun codspeed-xmas guide to see the files you can change.\nNothing was sent."
        );
    }

    if patch.text.len() > MAX_PATCH_BYTES {
        bail!(
            "This submission is {:.1} MB, above the {:.1} MB limit\nNothing was sent.",
            mb(patch.text.len()),
            mb(MAX_PATCH_BYTES)
        );
    }

    if std::io::stdin().is_terminal() && std::io::stdout().is_terminal() {
        let confirmed = Confirm::with_theme(&ui::prompt_theme())
            .with_prompt("Submit these changes?")
            .default(true)
            .interact()
            .context("Confirmation failed")?;
        if !confirmed {
            println!("  {}", MUTED.apply_to("Nothing was sent."));
            println!();
            return Ok(());
        }
    }

    let Patch { text, files } = patch;
    let noun = if files.len() == 1 { "file" } else { "files" };
    let spinner = ui::spinner(format!("Uploading {} {noun}…", files.len()));
    let result = api.submit(&token, &project.slug, text.clone());
    spinner.finish_and_clear();
    let submission_id = match result {
        Ok(id) => id,
        Err(SubmitError::PathsNotAllowed(paths)) => {
            bail!(
                "These files are outside what you can change: {}\nNothing was sent.",
                paths.join(", ")
            )
        }
        Err(SubmitError::DoesNotApply(detail)) => {
            bail!("This submission doesn't apply on the base commit: {detail}")
        }
        Err(SubmitError::Other(message)) => bail!("Submission failed: {message}. Try again."),
    };

    let dir = project.git_dir.join("codspeed-xmas").join("submissions");
    std::fs::create_dir_all(&dir).with_context(|| format!("Failed to create {}", dir.display()))?;
    let path = dir.join(format!("{submission_id}.patch"));
    std::fs::write(&path, text).with_context(|| format!("Failed to write {}", path.display()))?;
    let shown_path = std::env::current_dir()
        .ok()
        .and_then(|cwd| path.strip_prefix(cwd).ok().map(Path::to_path_buf))
        .unwrap_or_else(|| path.clone());

    ui::success(format!(
        "Submission {} received",
        BOLD.apply_to(format!("#{submission_id}"))
    ));
    println!();
    println!(
        "  {}",
        DIM.apply_to(format!("Your patch is kept in {}", shown_path.display()))
    );
    ui::next(
        "codspeed-xmas submissions",
        "follow the result, or keep optimizing",
    );
    println!();
    Ok(())
}

pub fn submissions() -> Result<()> {
    let project = current_project()?;
    let api = Api::new()?;
    let token = ensure_token(&api)?;
    let submissions = api.submissions(&token, &project.slug)?;
    println!();
    ui::header(&project.slug);
    println!();
    if submissions.is_empty() {
        println!("  {}", MUTED.apply_to("No submissions yet"));
        ui::next("codspeed-xmas submit", "send your changes");
    } else {
        print!("{}", format_submissions(submissions));
    }
    println!();
    Ok(())
}

fn mb(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

/// `2026-12-01T10:05:00Z` → `2026-12-01 10:05 UTC`.
fn format_date(created_at: &str) -> String {
    match (created_at.get(..10), created_at.get(11..16)) {
        (Some(date), Some(time)) => format!("{date} {time} UTC"),
        _ => created_at.to_string(),
    }
}

fn format_status(status: &str) -> String {
    match status {
        "succeeded" => GREEN.apply_to(format!("✓ {status}")).to_string(),
        "failed" => RED.apply_to(format!("✗ {status}")).to_string(),
        "pending" => BLUE.apply_to(format!("◐ {status}")).to_string(),
        other => MUTED.apply_to(format!("○ {other}")).to_string(),
    }
}

/// Aligned table, newest first.
pub fn format_submissions(mut submissions: Vec<Submission>) -> String {
    submissions.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let rows: Vec<[String; 3]> = submissions
        .into_iter()
        .map(|s| {
            [
                format!("#{}", s.submission_id),
                format_date(&s.created_at),
                s.status,
            ]
        })
        .collect();
    let width = |col: usize, title: &str| {
        rows.iter()
            .map(|row| row[col].chars().count())
            .chain([title.len()])
            .max()
            .unwrap_or(0)
    };
    let (w0, w1) = (width(0, "#"), width(1, "SUBMITTED"));
    let mut table = format!(
        "  {}\n",
        DIM.apply_to(format!("{:<w0$}  {:<w1$}  STATUS", "#", "SUBMITTED"))
    );
    for [id, date, status] in &rows {
        table.push_str(&format!(
            "  {id:<w0$}  {date:<w1$}  {}\n",
            format_status(status)
        ));
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;

    fn submission(id: &str, created_at: &str, status: &str) -> Submission {
        Submission {
            submission_id: id.to_string(),
            created_at: created_at.to_string(),
            status: status.to_string(),
        }
    }

    #[test]
    fn submissions_table() {
        let table = format_submissions(vec![
            submission("9", "2026-12-01T10:05:00Z", "succeeded"),
            submission("10", "2026-12-02T08:30:12Z", "pending"),
        ]);
        assert_eq!(
            table,
            "  #    SUBMITTED             STATUS\n  \
             #10  2026-12-02 08:30 UTC  ◐ pending\n  \
             #9   2026-12-01 10:05 UTC  ✓ succeeded\n"
        );
    }

    #[test]
    fn size_message_format() {
        assert_eq!(format!("{:.1}", mb(MAX_PATCH_BYTES)), "4.0");
        assert_eq!(format!("{:.1}", mb(5 * 1024 * 1024 + 300 * 1024)), "5.3");
    }

    #[test]
    fn allowed_paths_match_like_the_backend() {
        let allowed = allowed_matcher(&[
            "crates/monty/**".into(),
            "Cargo.lock".into(),
            "src/*.rs".into(),
        ])
        .unwrap();
        for path in [
            "crates/monty/src/lib.rs",
            "crates/monty/.hidden/x",
            "Cargo.lock",
            "src/a.rs",
        ] {
            assert!(allowed.is_match(path), "{path} should be allowed");
        }
        for path in [
            "crates/monty-bench/x.rs",
            "sub/Cargo.lock",
            "src/nested/a.rs",
            ".github/ci.yml",
        ] {
            assert!(!allowed.is_match(path), "{path} should not be allowed");
        }
    }
}
