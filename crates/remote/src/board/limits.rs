use dibs_core::{
    time::now,
    usage::{Usage, Window},
};
use serde::Serialize;

#[derive(Serialize)]
pub struct Limit {
    name: String,
    percent: i64,
    resets: i64,
}

pub fn all(usage: &Usage) -> Vec<Limit> {
    usage.windows.iter().filter(|w| w.resets_at > now()).map(limit).collect()
}

fn limit(w: &Window) -> Limit {
    Limit { name: w.label().into(), percent: percent(w), resets: w.resets_at }
}

fn percent(w: &Window) -> i64 {
    (w.used * 100.0).round() as i64
}

pub fn holding(usage: &Usage, pause_at: i64) -> Option<String> {
    usage.over(pause_at, now()).map(|w| format!("Holding new cards: {} at {}%", w.label(), percent(w)))
}
