use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use dialoguer::MultiSelect;
use indicatif::ProgressBar;

use crate::api::{Api, MAX_PATCH_BYTES, ProjectInfo, Submission, SubmitError};
use crate::auth::ensure_token;
use crate::git::{Project, ensure_git, git};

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
        let items: Vec<String> = projects
            .iter()
            .map(|p| format!("{}  {}", p.slug, p.description))
            .collect();
        let indexes = MultiSelect::new()
            .with_prompt("Select projects (space to toggle, enter to confirm)")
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
        create_project(&api, &token, &cwd, project)?;
    }
    Ok(())
}

fn create_project(api: &Api, token: &str, cwd: &Path, project: &ProjectInfo) -> Result<()> {
    let slug = &project.slug;
    let dest = cwd.join(slug);
    if dest.exists() {
        println!("./{slug} already exists, skipped");
        return Ok(());
    }

    print!("Downloading {slug}… ");
    std::io::stdout().flush()?;
    let url = api.bundle_url(token, slug)?;
    let mut bundle = tempfile::Builder::new()
        .suffix(".bundle")
        .tempfile()
        .context("Failed to create a temporary file")?;
    api.download(&url, bundle.as_file_mut())?;
    println!("done");

    let bundle_path = bundle.path().to_str().context("Invalid temporary path")?;
    git(cwd, &["clone", "--quiet", bundle_path, slug])?;
    git(&dest, &["remote", "remove", "origin"])?;
    git(&dest, &["config", "codspeed-xmas.project", slug])?;
    git(
        &dest,
        &["config", "codspeed-xmas.baseCommit", &project.base_commit],
    )?;

    println!("Created ./{slug}");
    println!();
    println!("Run the benchmarks:");
    println!("  cd {slug}");
    for line in project.how_to_run.lines() {
        println!("  {line}");
    }
    Ok(())
}

fn current_project() -> Result<Project> {
    ensure_git()?;
    let cwd = std::env::current_dir().context("Failed to read the current directory")?;
    Project::detect(&cwd)
}

pub fn diff() -> Result<()> {
    let patch = current_project()?.patch()?;
    if patch.text.is_empty() {
        println!("No changes against the base commit");
    } else {
        print!("{}", patch.text);
    }
    Ok(())
}

pub fn submit() -> Result<()> {
    let project = current_project()?;
    let patch = project.patch()?;
    if patch.text.is_empty() {
        bail!("Nothing to submit: no changes against the base commit");
    }
    if !patch.binary_paths.is_empty() {
        bail!(binary_files_message(&patch.binary_paths));
    }
    if patch.text.len() > MAX_PATCH_BYTES {
        bail!(
            "This submission is {:.1} MB, above the {:.1} MB limit",
            mb(patch.text.len()),
            mb(MAX_PATCH_BYTES)
        );
    }

    let api = Api::new()?;
    let token = ensure_token(&api)?;
    let text = patch.text;
    let spinner = ProgressBar::new_spinner().with_message("Uploading the submission…");
    spinner.enable_steady_tick(Duration::from_millis(100));
    let result = api.submit(&token, &project.slug, text.clone());
    spinner.finish_and_clear();
    let submission_id = match result {
        Ok(id) => id,
        Err(SubmitError::ProtectedPaths(paths)) => {
            bail!("These files can't be modified: {}", paths.join(", "))
        }
        Err(SubmitError::BinaryFiles(paths)) => bail!(binary_files_message(&paths)),
        Err(SubmitError::DoesNotApply(detail)) => {
            bail!("This submission doesn't apply on the base commit: {detail}")
        }
        Err(SubmitError::Other(message)) => bail!("Submission failed: {message}. Try again."),
    };

    let dir = project.git_dir.join("codspeed-xmas").join("submissions");
    std::fs::create_dir_all(&dir).with_context(|| format!("Failed to create {}", dir.display()))?;
    let path = dir.join(format!("{submission_id}.patch"));
    std::fs::write(&path, text).with_context(|| format!("Failed to write {}", path.display()))?;
    println!(
        "Submission #{submission_id} uploaded successfully. You can review the content of your submission at {}",
        path.display()
    );
    Ok(())
}

pub fn submissions() -> Result<()> {
    let project = current_project()?;
    let api = Api::new()?;
    let token = ensure_token(&api)?;
    let submissions = api.submissions(&token, &project.slug)?;
    if submissions.is_empty() {
        println!("No submissions yet for {}", project.slug);
    } else {
        print!("{}", format_submissions(submissions));
    }
    Ok(())
}

fn binary_files_message(paths: &[String]) -> String {
    format!("Binary files can't be submitted: {}", paths.join(", "))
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

/// Aligned table, newest first.
pub fn format_submissions(mut submissions: Vec<Submission>) -> String {
    submissions.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let mut rows = vec![[
        "ID".to_string(),
        "SUBMITTED".to_string(),
        "STATUS".to_string(),
    ]];
    rows.extend(
        submissions
            .into_iter()
            .map(|s| [s.submission_id, format_date(&s.created_at), s.status]),
    );
    let widths: Vec<usize> = (0..2)
        .map(|col| {
            rows.iter()
                .map(|row| row[col].chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    rows.iter()
        .map(|[id, date, status]| {
            format!(
                "{id:<w0$}  {date:<w1$}  {status}\n",
                w0 = widths[0],
                w1 = widths[1]
            )
        })
        .collect()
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
            submission("k3f9x2ab", "2026-12-01T10:05:00Z", "succeeded"),
            submission("a1b2c3d4", "2026-12-02T08:30:12Z", "pending"),
        ]);
        assert_eq!(
            table,
            "ID        SUBMITTED             STATUS\n\
             a1b2c3d4  2026-12-02 08:30 UTC  pending\n\
             k3f9x2ab  2026-12-01 10:05 UTC  succeeded\n"
        );
    }

    #[test]
    fn size_message_format() {
        assert_eq!(format!("{:.1}", mb(MAX_PATCH_BYTES)), "4.0");
        assert_eq!(format!("{:.1}", mb(5 * 1024 * 1024 + 300 * 1024)), "5.3");
    }
}
