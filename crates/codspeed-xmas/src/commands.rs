use std::io::{IsTerminal, Write};
use std::path::Path;
use std::time::Instant;

use anyhow::{Context, Result, bail};
use console::{Key, Term};
use globset::{GlobBuilder, GlobSet, GlobSetBuilder};
use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::api::{Api, MAX_PATCH_BYTES, ProjectInfo, Submission, SubmitError};
use crate::auth::ensure_token;
use crate::git::{Patch, Project, ensure_git, git};
use crate::picker;
use crate::ui::{self, BLUE, BOLD, DIM, GREEN, MUTED, ORANGE, RED};

pub fn init(names: Vec<String>) -> Result<()> {
    ensure_git()?;
    let api = Api::new()?;
    let token = ensure_token(&api, "start a project")?;
    let projects = api.projects(&token)?;
    if projects.is_empty() {
        bail!("No projects are available yet");
    }

    let selected: Vec<&ProjectInfo> = if names.is_empty() {
        if !std::io::stdin().is_terminal() {
            bail!("No project given: pass the projects, e.g. codspeed-xmas init <PROJECT>...");
        }
        let Some(indexes) = picker::pick(&projects)? else {
            std::process::exit(130);
        };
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
    if let [project] = selected[..] {
        println!();
        if create_project(&api, &token, &cwd, project)? {
            println!();
            print_guide(project);
            ui::next(format!("cd {}", project.slug), "and make it faster");
        }
        println!();
        return Ok(());
    }

    // Several projects: one after the other, then where to start instead of every guide
    let count = selected.len();
    let mut ready = Vec::new();
    for (i, project) in selected.into_iter().enumerate() {
        println!();
        println!(
            "  {} {}",
            ORANGE.apply_to(format!("[{}/{count}]", i + 1)),
            BLUE.apply_to(project.display_name())
        );
        if create_project(&api, &token, &cwd, project)? {
            ready.push(project);
        }
    }
    if !ready.is_empty() {
        println!();
        print_ready(&api, &cwd, &ready);
    }
    println!();
    Ok(())
}

/// The end of a multi-project init: the folders, then how to start on the first and move to the next.
fn print_ready(api: &Api, cwd: &Path, ready: &[&ProjectInfo]) {
    let first = ready[0];
    ui::success(format!(
        "{}  {}",
        BOLD.apply_to(format!("{} projects ready", ready.len())),
        MUTED.apply_to("each is measured and ranked on its own")
    ));
    let width = ready
        .iter()
        .map(|p| p.display_name().chars().count())
        .max()
        .unwrap_or(0);
    for project in ready {
        println!(
            "  {}  ./{}",
            BLUE.apply_to(format!("{:<width$}", project.display_name())),
            project.slug
        );
    }

    println!();
    println!("  {}", DIM.apply_to("Next"));
    println!(
        "  {} {}",
        BOLD.apply_to("Go start working on"),
        BLUE.apply_to(first.display_name())
    );
    println!(
        "  {}  {}",
        MUTED.apply_to("Cloned into"),
        home_relative(&cwd.join(&first.slug))
    );
    println!();
    let cd = format!("cd {}", first.slug);
    for (command, hint) in [
        (cd.as_str(), "go into your copy"),
        (
            "codspeed-xmas guide",
            "read the guide first: what you can change, how to run the benchmarks",
        ),
    ] {
        println!(
            "  {} {}  {}",
            ORANGE.apply_to("❯"),
            BOLD.apply_to(format!("{command:<19}")),
            DIM.apply_to(hint)
        );
    }
    println!(
        "    {}  {}",
        DIM.apply_to("or online"),
        BLUE.apply_to(api.project_page_url(&first.slug))
    );
    println!();
    let mut then = format!(
        "  {} codspeed-xmas diff {} codspeed-xmas submit",
        DIM.apply_to("then"),
        DIM.apply_to("·")
    );
    if let Some(second) = ready.get(1) {
        then.push_str(&format!(
            "  {} cd ../{}",
            DIM.apply_to("· next project:"),
            second.slug
        ));
    }
    println!("{then}");
}

/// `~/code/monty` for a path under the home directory.
fn home_relative(path: &Path) -> String {
    match dirs::home_dir().and_then(|home| path.strip_prefix(home).ok().map(Path::to_owned)) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

fn short_commit(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}

/// Downloads the project into `./<slug>`. False when that folder already exists.
fn create_project(api: &Api, token: &str, cwd: &Path, project: &ProjectInfo) -> Result<bool> {
    let slug = &project.slug;
    let dest = cwd.join(slug);
    if dest.exists() {
        ui::warning(format!(
            "{} already exists, skipped",
            BOLD.apply_to(format!("./{slug}"))
        ));
        return Ok(false);
    }

    let name = project.display_name();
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
    Ok(true)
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
    if !project.forbidden.is_empty() {
        println!("  {}", BOLD.apply_to("Not allowed"));
        for forbidden in &project.forbidden {
            println!(
                "    {}  {}",
                forbidden.text,
                DIM.apply_to(format!("since {}", forbidden.since))
            );
        }
        println!(
            "  {}",
            MUTED.apply_to("Submissions that do any of these are taken off the leaderboard.")
        );
        println!();
    }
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
    println!(
        "  {}",
        MUTED.apply_to(
            "Only your latest submission is measured: a new one cancels the run in progress."
        )
    );
    println!();
    println!(
        "  {}",
        DIM.apply_to("codspeed-xmas guide prints this again from inside the project.")
    );
}

pub fn guide() -> Result<()> {
    let project = current_project()?;
    let api = Api::new()?;
    let token = ensure_token(&api, "see the project guide")?;
    let projects = api.projects(&token)?;
    let info = project_info(&projects, &project.slug)?;
    println!();
    ui::header(info.display_name());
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

/// The patch, colored on a terminal and plain otherwise: `codspeed-xmas diff > changes.patch`
/// writes a file `git apply` takes. Notices go to stderr so they never end up in it.
pub fn diff() -> Result<()> {
    let patch = current_project()?.patch()?;
    if patch.text.is_empty() {
        eprintln!("No changes against the base commit");
    } else if std::io::stdout().is_terminal() {
        ui::print_patch(&patch.text);
    } else {
        print!("{}", patch.text);
    }
    Ok(())
}

/// What `submit` would send, file by file, like `git status`.
pub fn status() -> Result<()> {
    let project = current_project()?;
    let patch = project.patch()?;
    println!();
    if patch.text.is_empty() {
        println!(
            "  {}  {}",
            MUTED.apply_to("No changes"),
            DIM.apply_to(format!("against {}", short_commit(&project.base_commit)))
        );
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
    ui::next(
        "codspeed-xmas submit",
        "or codspeed-xmas diff to read the changes",
    );
    println!();
    Ok(())
}

/// `Submit these changes? ❯ Yes / n / d`: `d` prints the diff and asks again.
fn confirm_submit(patch: &str) -> Result<bool> {
    let term = Term::stdout();
    loop {
        print!(
            "  Submit these changes?  {} {}es  {}  n  {}  d  {} ",
            ORANGE.apply_to("❯"),
            BOLD.apply_to("Y"),
            DIM.apply_to("/"),
            DIM.apply_to("/"),
            DIM.apply_to("see the diff")
        );
        std::io::stdout().flush()?;
        let answer = loop {
            match term.read_key().context("Confirmation failed")? {
                Key::Enter | Key::Char('y' | 'Y') => break Some(true),
                Key::Char('n' | 'N') | Key::Escape => break Some(false),
                Key::Char('d' | 'D') => break None,
                _ => {}
            }
        };
        println!();
        match answer {
            Some(confirmed) => return Ok(confirmed),
            None => {
                println!();
                ui::print_patch(patch);
                println!();
            }
        }
    }
}

pub fn submit() -> Result<()> {
    let project = current_project()?;
    let patch = project.patch()?;
    if patch.text.is_empty() {
        bail!("Nothing to submit: no changes against the base commit");
    }

    let api = Api::new()?;
    let token = ensure_token(&api, "submit")?;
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
        if !confirm_submit(&patch.text)? {
            println!("  {}", MUTED.apply_to("Nothing was sent."));
            println!();
            return Ok(());
        }
        println!();
    }

    let Patch { text, files } = patch;
    let sending = format!(
        "{} {}",
        files.len(),
        if files.len() == 1 { "file" } else { "files" }
    );
    let started = Instant::now();
    let spinner = ui::spinner(format!("Sending {sending}"));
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
        "Sent {sending}  {}",
        DIM.apply_to(format!("in {:.1}s", started.elapsed().as_secs_f64()))
    ));
    println!();
    ui::success(format!(
        "Submission {} received",
        BOLD.apply_to(format!("#{submission_id}"))
    ));
    println!(
        "  {} Queued for measurement  {}",
        BLUE.apply_to("◐"),
        DIM.apply_to("a newer submission would cancel it")
    );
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
    let token = ensure_token(&api, "see your submissions")?;
    let submissions = api.submissions(&token, &project.slug)?;
    println!();
    ui::header(&project.slug);
    println!();
    if submissions.is_empty() {
        println!("  {}", MUTED.apply_to("No submissions yet"));
        ui::next("codspeed-xmas submit", "send your changes");
    } else {
        let any_cancelled = submissions.iter().any(|s| s.status == "cancelled");
        let any_unscored = submissions
            .iter()
            .any(|s| s.status == "succeeded" && s.score.is_none());
        let invalidated = invalidated_note(&submissions);
        print!(
            "{}",
            format_submissions(submissions, Timestamp::now(), &TimeZone::system())
        );
        if any_cancelled {
            println!();
            println!(
                "  {}",
                DIM.apply_to("Cancelled: a newer submission replaced its run. Only your latest one is measured.")
            );
        }
        if let Some(note) = invalidated {
            println!();
            print!("{note}");
        }
        if any_unscored {
            println!();
            println!(
                "  {}",
                DIM.apply_to("The score appears a few minutes after the run succeeds, once CodSpeed has processed the results.")
            );
        }
    }
    println!();
    Ok(())
}

fn mb(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

/// `just now`, `3 minutes ago`, `2 months ago`…
fn relative_time(then: Timestamp, now: Timestamp) -> String {
    const MINUTE: i64 = 60;
    const HOUR: i64 = 60 * MINUTE;
    const DAY: i64 = 24 * HOUR;
    const MONTH: i64 = 30 * DAY;
    const YEAR: i64 = 365 * DAY;
    let seconds = (now.as_second() - then.as_second()).max(0);
    let (count, unit) = match seconds {
        0..MINUTE => return "just now".to_string(),
        MINUTE..HOUR => (seconds / MINUTE, "minute"),
        HOUR..DAY => (seconds / HOUR, "hour"),
        DAY..MONTH => (seconds / DAY, "day"),
        MONTH..YEAR => (seconds / MONTH, "month"),
        _ => (seconds / YEAR, "year"),
    };
    format!("{count} {unit}{} ago", if count == 1 { "" } else { "s" })
}

/// Under the table, when some submissions were invalidated: what that means, and the rule each one broke.
fn invalidated_note(submissions: &[Submission]) -> Option<String> {
    let mut invalidated: Vec<&Submission> = submissions
        .iter()
        .filter(|s| s.status == "invalidated")
        .collect();
    if invalidated.is_empty() {
        return None;
    }
    invalidated.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let mut note = format!(
        "  {}\n",
        DIM.apply_to("Invalidated: it broke the contest rules and counts on no board.")
    );
    for s in invalidated {
        if let Some(ruling) = &s.ruling {
            note.push_str(&format!(
                "    {}\n",
                DIM.apply_to(format!("#{}  {ruling}", s.submission_id))
            ));
        }
    }
    Some(note)
}

fn format_status(status: &str, width: usize) -> String {
    let (icon, style) = match status {
        "succeeded" => ("✓", GREEN),
        "failed" => ("✗", RED),
        "pending" => ("◐", BLUE),
        "cancelled" => ("⊘", MUTED),
        "invalidated" => ("!", ORANGE),
        _ => ("○", MUTED),
    };
    style
        .apply_to(format!("{:<width$}", format!("{icon} {status}")))
        .to_string()
}

/// Aligned table, newest first: how long ago, the score, then the local time.
pub fn format_submissions(
    mut submissions: Vec<Submission>,
    now: Timestamp,
    tz: &TimeZone,
) -> String {
    submissions.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    let rows: Vec<[String; 5]> = submissions
        .into_iter()
        .map(|s| {
            let (ago, local) = match s.created_at.parse::<Timestamp>() {
                Ok(created) => (
                    relative_time(created, now),
                    created
                        .to_zoned(tz.clone())
                        .strftime("%b %-d %H:%M")
                        .to_string(),
                ),
                Err(_) => (s.created_at, String::new()),
            };
            let score = s
                .score
                .map(|score| format!("{score:.2}×"))
                .unwrap_or_default();
            [format!("#{}", s.submission_id), ago, s.status, score, local]
        })
        .collect();
    let width = |col: usize, title: &str| {
        rows.iter()
            .map(|row| row[col].chars().count())
            .chain([title.chars().count()])
            .max()
            .unwrap_or(0)
    };
    // Status cells get an icon and a space
    let (w0, w1, w2, w3) = (
        width(0, "#"),
        width(1, "SUBMITTED"),
        width(2, "STATUS") + 2,
        width(3, "SCORE"),
    );
    let mut table = format!(
        "  {}\n",
        DIM.apply_to(format!(
            "{:<w0$}  {:<w1$}  {:<w2$}  SCORE",
            "#", "SUBMITTED", "STATUS"
        ))
    );
    for [id, ago, status, score, local] in &rows {
        table.push_str(&format!(
            "  {id:<w0$}  {ago:<w1$}  {}  {}  {}\n",
            format_status(status, w2),
            BOLD.apply_to(format!("{score:<w3$}")),
            DIM.apply_to(local)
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
            ruling: None,
            score: None,
        }
    }

    #[test]
    fn submissions_table() {
        let now: Timestamp = "2026-12-02T10:30:00Z".parse().unwrap();
        let scored = Submission {
            score: Some(1.1349),
            ..submission("9", "2026-12-01T10:05:00.000Z", "succeeded")
        };
        let table = format_submissions(
            vec![
                scored,
                submission("8", "2026-11-30T10:05:00.000Z", "cancelled"),
                submission("10", "2026-12-02T08:30:00.000Z", "pending"),
            ],
            now,
            &TimeZone::UTC,
        );
        assert_eq!(
            table,
            "  #    SUBMITTED    STATUS       SCORE\n  \
             #10  2 hours ago  ◐ pending           Dec 2 08:30\n  \
             #9   1 day ago    ✓ succeeded  1.13×  Dec 1 10:05\n  \
             #8   2 days ago   ⊘ cancelled         Nov 30 10:05\n"
        );
    }

    #[test]
    fn invalidated_submissions_name_the_rule() {
        let ruled = Submission {
            ruling: Some("Caching results by input across calls or iterations".to_string()),
            ..submission("7", "2026-12-03T09:00:00.000Z", "invalidated")
        };
        let submissions = vec![
            submission("6", "2026-12-02T08:30:00.000Z", "invalidated"),
            ruled,
            submission("5", "2026-12-01T10:05:00.000Z", "succeeded"),
        ];
        assert_eq!(
            invalidated_note(&submissions).unwrap(),
            "  Invalidated: it broke the contest rules and counts on no board.\n    \
             #7  Caching results by input across calls or iterations\n"
        );
        let now: Timestamp = "2026-12-03T10:00:00Z".parse().unwrap();
        assert_eq!(
            format_submissions(submissions, now, &TimeZone::UTC),
            "  #   SUBMITTED   STATUS         SCORE\n  \
             #7  1 hour ago  ! invalidated         Dec 3 09:00\n  \
             #6  1 day ago   ! invalidated         Dec 2 08:30\n  \
             #5  1 day ago   ✓ succeeded           Dec 1 10:05\n"
        );
        assert_eq!(
            invalidated_note(&[submission("5", "2026-12-01T10:05:00.000Z", "succeeded")]),
            None
        );
    }

    #[test]
    fn relative_times() {
        let now: Timestamp = "2026-12-02T10:30:00Z".parse().unwrap();
        let ago = |s: &str| relative_time(s.parse().unwrap(), now);
        assert_eq!(ago("2026-12-02T10:29:30Z"), "just now");
        assert_eq!(ago("2026-12-02T10:29:00Z"), "1 minute ago");
        assert_eq!(ago("2026-12-02T07:30:00Z"), "3 hours ago");
        assert_eq!(ago("2026-10-01T10:30:00Z"), "2 months ago");
        assert_eq!(ago("2024-12-01T10:30:00Z"), "2 years ago");
        // A clock slightly behind the server's never reads "in the future"
        assert_eq!(ago("2026-12-02T10:31:00Z"), "just now");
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
