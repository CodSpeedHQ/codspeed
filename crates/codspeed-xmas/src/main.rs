use std::process::ExitCode;

use clap::{Parser, Subcommand};
use codspeed_xmas::commands;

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
    /// Print the patch that `submit` would upload
    Diff,
    /// Submit your changes to the current project
    Submit,
    /// List your submissions to the current project
    Submissions,
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Init { projects } => commands::init(projects),
        Command::Diff => commands::diff(),
        Command::Submit => commands::submit(),
        Command::Submissions => commands::submissions(),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}
