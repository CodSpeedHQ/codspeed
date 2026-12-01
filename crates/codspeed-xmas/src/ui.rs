//! Terminal styling shared by the commands. Colors are 256-color approximations of the xMas palette.

use std::fmt::Display;
use std::time::Duration;

use console::{Style, style};
use dialoguer::theme::ColorfulTheme;
use indicatif::{ProgressBar, ProgressStyle};

use crate::git::FileStat;

pub const ORANGE: Style = Style::new().color256(209);
pub const GREEN: Style = Style::new().color256(79);
pub const RED: Style = Style::new().color256(203);
pub const YELLOW: Style = Style::new().color256(221);
pub const BLUE: Style = Style::new().color256(117);
pub const MUTED: Style = Style::new().color256(248);
pub const DIM: Style = Style::new().color256(243);
pub const BOLD: Style = Style::new().bold();

const BAR_MAX_WIDTH: usize = 20;

pub fn success(message: impl Display) {
    println!("  {} {message}", GREEN.apply_to("✓"));
}

pub fn warning(message: impl Display) {
    println!("  {} {message}", YELLOW.apply_to("!"));
}

/// `×Mas Performance Challenge · <context>`
pub fn header(context: impl Display) {
    println!(
        "  {} {}  {}  {}",
        ORANGE.bold().apply_to("×Mas"),
        BOLD.apply_to("Performance Challenge"),
        DIM.apply_to("·"),
        BLUE.apply_to(context)
    );
}

/// The command to run next, with a short hint.
pub fn next(command: impl Display, hint: impl Display) {
    println!();
    println!("  {}", DIM.apply_to("Next"));
    println!(
        "  {} {}  {}",
        ORANGE.apply_to("❯"),
        BOLD.apply_to(command),
        DIM.apply_to(hint)
    );
}

pub fn spinner(message: impl Into<String>) -> ProgressBar {
    let style = ProgressStyle::with_template("  {spinner:.209} {msg}")
        .expect("valid spinner template")
        .tick_strings(&[crate::cody::SPINNER.as_slice(), &[" "]].concat());
    let spinner = ProgressBar::new_spinner()
        .with_style(style)
        .with_message(message.into());
    spinner.enable_steady_tick(Duration::from_millis(90));
    spinner
}

/// Prompt theme matching the palette. dialoguer draws on stderr.
pub fn prompt_theme() -> ColorfulTheme {
    ColorfulTheme {
        prompt_prefix: style("❯".to_string()).for_stderr().color256(209),
        success_prefix: style("✓".to_string()).for_stderr().color256(79),
        error_prefix: style("✗".to_string()).for_stderr().color256(203),
        active_item_prefix: style("❯".to_string()).for_stderr().color256(209),
        checked_item_prefix: style("◉".to_string()).for_stderr().color256(79),
        unchecked_item_prefix: style("○".to_string()).for_stderr().color256(243),
        active_item_style: Style::new().for_stderr().bold(),
        hint_style: Style::new().for_stderr().color256(243),
        values_style: Style::new().for_stderr().color256(117),
        defaults_style: Style::new().for_stderr().color256(117),
        ..ColorfulTheme::default()
    }
}

pub fn size(bytes: usize) -> String {
    match bytes {
        0..1024 => format!("{bytes} B"),
        1024..1_048_576 => format!("{:.1} KB", bytes as f64 / 1024.0),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

/// `3 files · +111 -20`
pub fn totals(files: &[FileStat]) -> String {
    let added: usize = files.iter().map(|f| f.added).sum();
    let removed: usize = files.iter().map(|f| f.removed).sum();
    let noun = if files.len() == 1 { "file" } else { "files" };
    format!(
        "{} {} {} {}",
        BOLD.apply_to(format!("{} {noun}", files.len())),
        DIM.apply_to("·"),
        GREEN.apply_to(format!("+{added}")),
        RED.apply_to(format!("-{removed}"))
    )
}

/// One line per file, `git status` style, with a change bar. Files touching `outside` paths are flagged.
pub fn print_files(files: &[FileStat], outside: &[&str]) {
    let path_width = files
        .iter()
        .map(|f| f.path.chars().count())
        .max()
        .unwrap_or(0);
    let added_width = files
        .iter()
        .map(|f| f.added.to_string().len())
        .max()
        .unwrap_or(0)
        + 1;
    let removed_width = files
        .iter()
        .map(|f| f.removed.to_string().len())
        .max()
        .unwrap_or(0)
        + 1;
    let max_changes = files.iter().map(|f| f.added + f.removed).max().unwrap_or(0);
    let bar = |count: usize| {
        if count == 0 {
            0
        } else if max_changes <= BAR_MAX_WIDTH {
            count
        } else {
            (count * BAR_MAX_WIDTH / max_changes).max(1)
        }
    };
    for file in files {
        let status = match file.status {
            'A' => GREEN,
            'D' => RED,
            'R' => BLUE,
            _ => YELLOW,
        }
        .apply_to(file.status);
        let path = format!("{:<path_width$}", file.path);
        let mut line = if file.binary {
            format!("  {status}  {path}  {}", MUTED.apply_to("binary"))
        } else {
            let mut line = format!(
                "  {status}  {path}  {}  {}",
                GREEN.apply_to(format!("{:<added_width$}", format!("+{}", file.added))),
                RED.apply_to(format!("{:<removed_width$}", format!("-{}", file.removed))),
            );
            let (added_bar, removed_bar) = (bar(file.added), bar(file.removed));
            if added_bar + removed_bar > 0 {
                line.push_str(&format!(
                    "  {}{}",
                    GREEN.apply_to("▪".repeat(added_bar)),
                    RED.apply_to("▪".repeat(removed_bar))
                ));
            }
            line
        };
        if let Some(old_path) = &file.old_path {
            line.push_str(&format!("  {}", DIM.apply_to(format!("from {old_path}"))));
        }
        if file.paths().any(|path| outside.contains(&path)) {
            line.push_str(&format!("  {}", RED.apply_to("✗ not allowed")));
        }
        println!("{line}");
    }
}

/// The patch with `git diff`-like colors, unindented so it stays copyable.
pub fn print_patch(text: &str) {
    let mut in_hunk = false;
    for line in text.lines() {
        if line.starts_with("diff --git ") {
            in_hunk = false;
            println!("{}", BOLD.apply_to(line));
        } else if let Some(rest) = line.strip_prefix("@@") {
            in_hunk = true;
            match rest.find("@@") {
                Some(end) => {
                    let (range, context) = rest.split_at(end + 2);
                    println!(
                        "{}{}",
                        BLUE.apply_to(format!("@@{range}")),
                        DIM.apply_to(context)
                    );
                }
                None => println!("{}", BLUE.apply_to(line)),
            }
        } else if !in_hunk {
            println!("{}", DIM.apply_to(line));
        } else if line.starts_with('+') {
            println!("{}", GREEN.apply_to(line));
        } else if line.starts_with('-') {
            println!("{}", RED.apply_to(line));
        } else if line.starts_with('\\') {
            println!("{}", DIM.apply_to(line));
        } else {
            println!("{line}");
        }
    }
}
