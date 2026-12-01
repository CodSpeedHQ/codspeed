//! Cody waiting for the browser login (design board "CLI · 00"): the ASCII cod in falling snow,
//! next to a spinner. Small terminals and pipes get the spinner alone.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use console::{Style, Term};
use indicatif::ProgressBar;

use crate::ui::{self, DIM, MUTED, ORANGE};

const ROWS: usize = 12;
const CODY_TOP: usize = 2;
const LEFT_WIDTH: usize = 10;
const RIGHT_WIDTH: usize = 8;
const MIN_ROWS: u16 = 16;
const FRAME: Duration = Duration::from_millis(90);

const CODY: [&str; 8] = [
    "          .:++:      ",
    "        o++xxxx++    ",
    "       .:=oooooo=:.  ",
    "     :+xxxxxxxx@@@xx:",
    "  +::xxxxxxxxxx@.@xx>",
    "   ++xxxxxxxxxxxxxx: ",
    " :++++=xxxxxxxxx+:   ",
    "      +   :x+:       ",
];
/// Per character of `CODY`: blue body, white belly, orange fins.
const CODY_COLORS: [&str; 8] = [
    "ooooooooooooooo      ",
    "wwwwwwwwwoooooooo    ",
    "bbbbbbbbbwwwwwwwwbb  ",
    "bbbbbbbbbbbbbbbwwwbbb",
    "oooobbbbbbbbbbbwbwbbb",
    "ooooobbbbbbbbbbbbbbb ",
    "oooooobbbbbbbbbbbb   ",
    "ooooooobbbbbbb       ",
];
/// Snowflakes as (column, first row, milliseconds per row).
const LEFT_FLAKES: [(usize, usize, u128); 6] = [
    (1, 0, 520),
    (5, 3, 700),
    (3, 7, 610),
    (9, 1, 580),
    (8, 9, 660),
    (6, 5, 740),
];
const RIGHT_FLAKES: [(usize, usize, u128); 4] =
    [(2, 2, 560), (6, 6, 760), (7, 0, 640), (4, 10, 600)];
pub const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub enum Waiting {
    Spinner(ProgressBar),
    Drawing {
        stop: Arc<AtomicBool>,
        thread: Option<JoinHandle<()>>,
    },
}

impl Waiting {
    pub fn start(message: &'static str) -> Waiting {
        let term = Term::stdout();
        let (rows, columns) = term.size();
        if !term.is_term() || usize::from(columns) < frame_width(message) || rows < MIN_ROWS {
            return Waiting::Spinner(ui::spinner(format!(
                "{message}  {}",
                DIM.apply_to("ctrl+c to cancel")
            )));
        }
        let stop = Arc::new(AtomicBool::new(false));
        let thread = std::thread::spawn({
            let stop = stop.clone();
            move || draw(&term, message, &stop)
        });
        Waiting::Drawing {
            stop,
            thread: Some(thread),
        }
    }

    /// Stops the animation and erases it.
    pub fn finish(self) {
        drop(self);
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        match self {
            Waiting::Spinner(spinner) => spinner.finish_and_clear(),
            Waiting::Drawing { stop, thread } => {
                stop.store(true, Ordering::Relaxed);
                if let Some(thread) = thread.take() {
                    let _ = thread.join();
                }
            }
        }
    }
}

fn draw(term: &Term, message: &str, stop: &AtomicBool) {
    let _ = term.hide_cursor();
    // Start a little in, so the snow is already falling on the first frame
    let start = Instant::now() - Duration::from_millis(1400);
    let mut drawn = false;
    while !stop.load(Ordering::Relaxed) {
        if drawn {
            let _ = term.move_cursor_up(ROWS);
        }
        for line in frame(start.elapsed().as_millis(), message) {
            let _ = term.clear_line();
            let _ = term.write_line(&line);
        }
        drawn = true;
        std::thread::sleep(FRAME);
    }
    if drawn {
        let _ = term.clear_last_lines(ROWS);
    }
    let _ = term.show_cursor();
}

fn frame(t: u128, message: &str) -> Vec<String> {
    let left = snow(&LEFT_FLAKES, LEFT_WIDTH, t);
    let right = snow(&RIGHT_FLAKES, RIGHT_WIDTH, t);
    (0..ROWS)
        .map(|y| {
            let mut line = format!("  {}", MUTED.apply_to(&left[y]));
            match y.checked_sub(CODY_TOP).filter(|&row| row < CODY.len()) {
                Some(row) => line.push_str(&cody_row(row)),
                None => line.push_str(&" ".repeat(CODY[0].len())),
            }
            line.push_str(&MUTED.apply_to(&right[y]).to_string());
            if y == CODY_TOP + 3 {
                let tick = SPINNER[(t / FRAME.as_millis()) as usize % SPINNER.len()];
                line.push_str(&format!("{} {message}", ORANGE.apply_to(tick)));
            } else if y == CODY_TOP + 4 {
                line.push_str(&format!("  {}", DIM.apply_to("ctrl+c to cancel")));
            }
            line
        })
        .collect()
}

/// Columns of the widest row, the one holding the spinner and `message`.
fn frame_width(message: &str) -> usize {
    2 + LEFT_WIDTH + CODY[0].len() + RIGHT_WIDTH + 2 + console::measure_text_width(message)
}

fn snow(flakes: &[(usize, usize, u128)], width: usize, t: u128) -> Vec<String> {
    let mut cells = vec![vec![' '; width]; ROWS];
    if t > 300 {
        for &(x, y, period) in flakes {
            let k = t / period;
            cells[(y + k as usize) % ROWS][x] = if k.is_multiple_of(3) { '*' } else { '·' };
        }
    }
    cells.into_iter().map(String::from_iter).collect()
}

fn cody_row(row: usize) -> String {
    let style = |class: char| match class {
        'b' => Style::new().color256(75),
        'w' => Style::new().color256(231),
        'o' => Style::new().color256(209),
        _ => Style::new(),
    };
    let mut out = String::new();
    for (glyph, class) in CODY[row].chars().zip(CODY_COLORS[row].chars()) {
        if glyph == ' ' {
            out.push(' ');
        } else {
            out.push_str(&style(class).apply_to(glyph).to_string());
        }
    }
    out
}
