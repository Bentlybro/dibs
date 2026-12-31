//! Your Claude plan's limits, as the workers last saw them.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Window {
    pub name: String,
    /// 0.0 to 1.0.
    pub used: f64,
    pub resets_at: i64,
    pub blocked: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Usage {
    pub windows: Vec<Window>,
}

impl Usage {
    /// The first window that says "stop starting cards", if any.
    /// Windows whose reset time has passed no longer count.
    pub fn over(&self, pause_at_percent: i64, now: i64) -> Option<&Window> {
        self.windows
            .iter()
            .filter(|w| w.resets_at > now)
            .find(|w| w.blocked || w.used * 100.0 >= pause_at_percent as f64)
    }

    pub fn merge(&mut self, w: Window) {
        match self.windows.iter_mut().find(|x| x.name == w.name) {
            Some(x) => *x = w,
            None => self.windows.push(w),
        }
    }
}

impl Window {
    pub fn label(&self) -> &str {
        match self.name.as_str() {
            "five_hour" => "5-hour limit",
            "seven_day" => "weekly limit",
            other => other,
        }
    }
}
