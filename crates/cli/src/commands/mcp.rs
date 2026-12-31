use anyhow::{Context, bail};
use dibs_core::Store;
use dibs_mcp::Role;

/// `dibs mcp --role worker --card 12`, started by Claude, not by hand.
pub fn run(args: &[String]) -> anyhow::Result<()> {
    let value = |flag: &str| args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1));
    let id = |flag: &str| -> anyhow::Result<i64> {
        value(flag).with_context(|| format!("{flag} is missing"))?.parse().with_context(|| format!("{flag} is not a number"))
    };
    let role = match value("--role").map(String::as_str) {
        Some("planner") => Role::Planner { project: id("--project")? },
        Some("chat") => Role::Chat { project: id("--project")? },
        Some("session") => Role::Session { project: id("--project")? },
        Some("worker") => Role::Worker { card: id("--card")? },
        Some("checker") => Role::Checker { card: id("--card")? },
        _ => bail!("--role must be planner, chat, session, worker or checker"),
    };
    dibs_mcp::serve(&Store::open_default()?, role, std::io::stdin().lock(), std::io::stdout().lock())
}
