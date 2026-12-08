use std::process::ExitCode;

use clap::{Parser, Subcommand};
use codspeed_xmas::commands;
use codspeed_xmas::update::UpdateCheck;
use console::{Term, style};

/// Take part in CodSpeed's xMas Performance Challenge.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Download contest projects into the current directory
    Init {
        /// Project slugs (`monty`) or repositories (`pydantic/monty`); prompts for a selection when omitted
        projects: Vec<String>,
    },
    /// List the files `submit` would send, like `git status`
    Status,
    /// Print the patch that `submit` would upload; `diff > changes.patch` writes it to a file
    Diff,
    /// Submit your changes to the current project
    Submit,
    /// List your submissions to the current project
    Submissions,
    /// Recall how to work on the current project: what you can change, what is not allowed, how to run and submit
    Guide,
}

fn main() -> ExitCode {
    // Prompts and spinners hide the cursor; a SIGINT would otherwise leave it hidden
    let _ = ctrlc::set_handler(|| {
        let _ = Term::stderr().show_cursor();
        let _ = Term::stdout().show_cursor();
        std::process::exit(130);
    });
    let command = Cli::parse().command;
    let update = UpdateCheck::start();
    let result = match command {
        Command::Init { projects } => commands::init(projects),
        Command::Diff => commands::diff(),
        Command::Submit => commands::submit(),
        Command::Submissions => commands::submissions(),
        Command::Guide => commands::guide(),
        Command::Status => commands::status(),
    };
    // Before the error, which stays the last thing printed
    let notified = update.report();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let message = format!("{error:#}");
            let (first, rest) = message.split_once('\n').unwrap_or((&message, ""));
            if !notified {
                eprintln!();
            }
            eprintln!(
                "  {} {}",
                style("✗").for_stderr().color256(203),
                style(first).for_stderr().bold()
            );
            // Details (git output, server messages, hints) go under the message
            for line in rest.lines() {
                eprintln!("    {}", style(line).for_stderr().color256(248));
            }
            eprintln!();
            ExitCode::FAILURE
        }
    }
}
