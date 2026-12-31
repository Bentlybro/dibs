//! The `dibs` command.

mod commands;

use std::process::ExitCode;

const HELP: &str = "dibs: a board of cards that Claude workers pick up

  dibs                 open this folder in the window, as a project
  dibs open            the same, even for your user folder
  dibs plan [args]     talk to the planner here; extra args go to claude,
                       for example: dibs plan --continue
  dibs resume [id]     resume one of your own Claude sessions with the board added;
                       without an id, pick from a list
  dibs add <idea>      drop an idea on this folder's board
  dibs list            print this folder's board
  dibs check           see whether everything dibs needs is here
  dibs help            show this";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or_default();
    let result = match args.first().map(String::as_str) {
        None => commands::open::run(),
        Some("open") => commands::open::this_folder(),
        Some("plan") => commands::plan::run(rest),
        Some("resume") => commands::resume::run(rest),
        Some("add") => commands::add::run(rest),
        Some("list") => commands::list::run(),
        Some("check") => commands::check::run(),
        Some("mcp") => commands::mcp::run(rest),
        Some("help" | "--help" | "-h") => {
            println!("{HELP}");
            Ok(())
        }
        Some(other) => Err(anyhow::anyhow!("I don't know \"{other}\".\n\n{HELP}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}
