//! The project picker of `init`: `[x]` boxes, the cursor's project detailed under the list. Draws on stderr.

use anyhow::{Context, Result};
use console::{Key, Style, Term, measure_text_width, pad_str, truncate_str};

use crate::api::ProjectInfo;
use crate::ui::{BLUE, BOLD, DIM, MUTED, ORANGE};

/// Indexes of the picked projects: the ticked ones, or the cursor's when none is. `None` when cancelled.
pub fn pick(projects: &[ProjectInfo]) -> Result<Option<Vec<usize>>> {
    let term = Term::stderr();
    let mut picker = Picker {
        projects,
        cursor: 0,
        top: 0,
        ticked: vec![false; projects.len()],
    };
    term.hide_cursor().ok();
    let _cursor = ShowCursorOnDrop(&term);
    let mut drawn = 0;
    let result = loop {
        // One write that overwrites the previous frame: clearing it first would flicker
        let (rows, columns) = term.size();
        let lines = picker.render(columns as usize, rows as usize);
        let mut frame = String::new();
        if drawn > 0 {
            frame.push_str(&format!("\x1b[{drawn}F"));
        }
        for line in &lines {
            frame.push_str(line);
            frame.push_str("\x1b[K\n");
        }
        frame.push_str("\x1b[J");
        term.write_str(&frame).context("Project selection failed")?;
        drawn = lines.len();
        match term.read_key() {
            Ok(Key::ArrowUp | Key::Char('k')) => picker.step(-1),
            Ok(Key::ArrowDown | Key::Char('j') | Key::Tab) => picker.step(1),
            Ok(Key::Char(' ')) => picker.ticked[picker.cursor] ^= true,
            Ok(Key::Char('a')) => {
                let all = picker.ticked.iter().all(|&t| t);
                picker.ticked.fill(!all);
            }
            Ok(Key::Enter) => break Some(picker.picked()),
            Ok(Key::Escape | Key::Char('q') | Key::CtrlC) | Err(_) => break None,
            Ok(_) => {}
        }
    };
    term.clear_last_lines(drawn).ok();
    Ok(result)
}

struct ShowCursorOnDrop<'a>(&'a Term);

impl Drop for ShowCursorOnDrop<'_> {
    fn drop(&mut self) {
        self.0.show_cursor().ok();
    }
}

struct Picker<'a> {
    projects: &'a [ProjectInfo],
    cursor: usize,
    /// First project shown when the list is taller than the terminal
    top: usize,
    ticked: Vec<bool>,
}

impl Picker<'_> {
    fn step(&mut self, by: isize) {
        let len = self.projects.len() as isize;
        self.cursor = (self.cursor as isize + by).rem_euclid(len) as usize;
    }

    fn picked(&self) -> Vec<usize> {
        let ticked: Vec<usize> = (0..self.ticked.len()).filter(|&i| self.ticked[i]).collect();
        if ticked.is_empty() {
            vec![self.cursor]
        } else {
            ticked
        }
    }

    /// Every line fits in `columns`: a wrapped line would break the redraw. The frame and the line under it
    /// fit in `rows`, scrolling the list to the cursor: `\x1b[{drawn}F` cannot reach a line scrolled off.
    fn render(&mut self, columns: usize, rows: usize) -> Vec<String> {
        let fit = |line: String| truncate_str(&line, columns.saturating_sub(1), "…").into_owned();
        let selected = self.ticked.iter().filter(|&&t| t).count();
        let mut lines = vec![
            fit(format!(
                "  {}{}",
                BOLD.for_stderr().apply_to("Pick your projects"),
                if selected > 0 {
                    format!(
                        "  {}",
                        ORANGE.for_stderr().apply_to(format!("{selected} selected"))
                    )
                } else {
                    String::new()
                }
            )),
            fit(format!(
                "  {}",
                DIM.for_stderr()
                    .apply_to("↑↓ move · space select · a all · enter start · esc quit")
            )),
            String::new(),
        ];

        let name_width = self
            .projects
            .iter()
            .map(|p| measure_text_width(p.display_name()))
            .max()
            .unwrap_or(0);
        let tag_width = self
            .projects
            .iter()
            .map(|p| measure_text_width(&language_tag(p.language.as_deref())))
            .max()
            .unwrap_or(0);
        let visible = rows.saturating_sub(FIXED_LINES + 1).max(1);
        self.top = self
            .top
            .clamp(self.cursor.saturating_sub(visible - 1), self.cursor);
        let shown = self.top..(self.top + visible).min(self.projects.len());
        for (i, project) in self
            .projects
            .iter()
            .enumerate()
            .take(shown.end)
            .skip(shown.start)
        {
            let active = i == self.cursor;
            let cursor = if active {
                ORANGE.for_stderr().apply_to("❯").to_string()
            } else {
                " ".to_string()
            };
            let check = if self.ticked[i] {
                ORANGE.for_stderr().apply_to("[x]").to_string()
            } else {
                "[ ]".to_string()
            };
            let name = pad_str(
                project.display_name(),
                name_width,
                console::Alignment::Left,
                None,
            );
            let name = if active {
                BOLD.for_stderr().apply_to(name).to_string()
            } else {
                name.into_owned()
            };
            let tag = language_tag(project.language.as_deref());
            let tag = pad_str(&tag, tag_width, console::Alignment::Left, None);
            lines.push(fit(format!(
                "  {cursor} {check} {name}  {tag}  {}",
                MUTED.for_stderr().apply_to(&project.description)
            )));
        }

        let project = &self.projects[self.cursor];
        let bar = DIM.for_stderr().apply_to("│");
        lines.push(String::new());
        lines.push(fit(format!(
            "  {bar} {}",
            BLUE.for_stderr().apply_to(project.display_name())
        )));
        lines.push(fit(format!(
            "  {bar} {}  {}",
            MUTED.for_stderr().apply_to("You can change"),
            project.allowed_paths.join(", ")
        )));
        lines.push(String::new());
        lines
    }
}

/// The header's three lines and the four under the list
const FIXED_LINES: usize = 7;

/// A chip in the language's GitHub color, `[Rust]` without colors.
fn language_tag(language: Option<&str>) -> String {
    let Some(language) = language else {
        return String::new();
    };
    if !console::colors_enabled_stderr() {
        return format!("[{language}]");
    }
    // 256-color approximations of GitHub's language colors, with a readable foreground
    let (background, foreground) = match language.split('/').next().unwrap_or(language) {
        "Rust" => (180, 232),
        "Python" => (67, 255),
        "Go" => (38, 232),
        "TypeScript" => (32, 255),
        "JavaScript" => (185, 232),
        "C++" => (204, 232),
        _ => (240, 255),
    };
    Style::new()
        .for_stderr()
        .on_color256(background)
        .color256(foreground)
        .apply_to(format!(" {language} "))
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_terminals_scroll_the_list_to_the_cursor() {
        let projects: Vec<ProjectInfo> = (0..5)
            .map(|i| ProjectInfo {
                slug: format!("p{i}"),
                repo: None,
                description: String::new(),
                base_commit: String::new(),
                allowed_paths: vec![],
                how_to_run: String::new(),
                language: None,
                forbidden: vec![],
            })
            .collect();
        let mut picker = Picker {
            projects: &projects,
            cursor: 0,
            top: 0,
            ticked: vec![false; projects.len()],
        };
        let shown = |picker: &mut Picker| -> Vec<String> {
            let lines = picker.render(80, 10);
            assert!(lines.len() < 10);
            projects
                .iter()
                .map(|p| p.slug.clone())
                .filter(|slug| lines.iter().any(|l| l.contains(&format!("] {slug}"))))
                .collect()
        };
        assert_eq!(shown(&mut picker), ["p0", "p1"]);
        picker.step(-1);
        assert_eq!(shown(&mut picker), ["p3", "p4"]);
        picker.step(-1);
        picker.step(-1);
        assert_eq!(shown(&mut picker), ["p2", "p3"]);
    }
}
