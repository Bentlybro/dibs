use serde::{Deserialize, Serialize};

/// Something only you can decide, asked by the planner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Question {
    pub id: i64,
    pub project_id: i64,
    pub ts: i64,
    pub text: String,
    /// Short answers to press. There is always room for your own words.
    pub choices: Vec<String>,
}
