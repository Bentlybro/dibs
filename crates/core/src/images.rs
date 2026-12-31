//! Pictures travel as file paths: one per line in the board file, and as a
//! short list in what an agent is told.

pub fn pack(paths: &[String]) -> String {
    paths.join("\n")
}

pub fn unpack(s: &str) -> Vec<String> {
    s.lines().map(str::to_string).collect()
}

/// `text` followed by the pictures that belong to it.
pub fn mention(text: &str, paths: &[String]) -> String {
    if paths.is_empty() {
        return text.to_string();
    }
    let list: String = paths.iter().map(|p| format!("\n- {p}")).collect();
    format!("{text}\n\nPictures (look at each one with Read):{list}").trim_start().to_string()
}
