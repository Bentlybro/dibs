mod args;
mod checker;
mod planner;
mod said;
mod session;
mod shared;
mod similar;
mod worker;

use dibs_core::Store;
use serde_json::{Value, json};

use crate::Role;
use said::Quotes;

pub fn list(role: Role) -> Vec<Value> {
    let mut tools = match role {
        Role::Planner { .. } => planner::list(),
        Role::Chat { .. } => [planner::list(), planner::ask::list()].concat(),
        Role::Session { .. } => [planner::list(), session::list()].concat(),
        Role::Worker { .. } => worker::list(),
        Role::Checker { .. } => checker::list(),
    };
    tools.push(shared::read_card_def());
    tools
}

pub fn call(store: &Store, role: Role, name: &str, args: &Value) -> anyhow::Result<String> {
    if name == "read_card" {
        let project = match role {
            Role::Planner { project } | Role::Chat { project } | Role::Session { project } => project,
            Role::Worker { card } | Role::Checker { card } => store.card(card)?.project_id,
        };
        return shared::read_card(store, project, args);
    }
    match role {
        Role::Planner { project } => planner::call(store, project, name, args, Quotes::AsGiven),
        Role::Chat { project } => match planner::ask::call(store, project, name, args) {
            Some(done) => done,
            None => planner::call(store, project, name, args, Quotes::Checked),
        },
        Role::Session { project } => match session::call(store, project, name, args) {
            Some(done) => done,
            None => planner::call(store, project, name, args, Quotes::AsGiven),
        },
        Role::Worker { card } => worker::call(store, card, name, args),
        Role::Checker { card } => checker::call(store, card, name, args),
    }
}

/// A tool definition. `props` is the JSON Schema `properties` object.
fn tool(name: &str, description: &str, props: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": { "type": "object", "properties": props, "required": required },
    })
}
