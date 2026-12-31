//! Earlier chats that the planner can't simply resume: from Codex, or from
//! Claude in another folder. What was said is written to a file, which the
//! planner then reads. The chats themselves are only ever read.

mod codex;
mod handover;
mod transcript;

use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::sessions;

use handover::{handover, message};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Claude,
    Codex,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Claude => "Claude",
            Self::Codex => "Codex",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Chat {
    pub source: Source,
    pub id: String,
    pub title: String,
    /// The folder it was held in.
    pub folder: PathBuf,
    file: PathBuf,
    pub last_used: i64,
    /// Held in the project's folder, or it names the project.
    pub near: bool,
}

impl Chat {
    /// One without a file behind it, to try the window with.
    pub fn new(source: Source, id: &str, title: &str, folder: &str, near: bool) -> Self {
        Self { source, id: id.into(), title: title.into(), folder: folder.into(), file: PathBuf::new(), last_used: 0, near }
    }
}

/// Every chat the planner of `project` could learn from, and what went wrong
/// if some could not be listed. `docs` is a folder you may have used Claude in.
pub fn older(project: &Path, also: &str, docs: Option<&Path>) -> (Vec<Chat>, Option<String>) {
    let mut chats = docs.filter(|d| *d != project).map(|d| claude_in(d, project, also)).unwrap_or_default();
    let problem = match codex(project, also) {
        Ok(more) => {
            chats.extend(more);
            None
        }
        Err(e) => Some(format!("Your Codex chats can't be listed. {e:#}")),
    };
    (sorted(chats), problem)
}

/// What was said in these chats, written out for the planner. Very long ones
/// can take half a minute.
pub fn read(chats: &[Chat]) -> anyhow::Result<String> {
    let words: anyhow::Result<Vec<String>> = chats
        .iter()
        .map(|c| Ok(message(c, &handover(c).with_context(|| format!("Could not read \"{}\"", c.title))?)))
        .collect();
    Ok(words?.join("\n\n"))
}

/// Every Codex chat you had yourself. Those about `project` come first, then
/// the newest. `also` is another name for it, such as the game's.
fn codex(project: &Path, also: &str) -> anyhow::Result<Vec<Chat>> {
    Ok(sorted(codex::all(&codex::home(), &About::new(project, also))?))
}

/// Claude chats held in another folder, such as your docs.
fn claude_in(folder: &Path, project: &Path, also: &str) -> Vec<Chat> {
    let about = About::new(project, also);
    let chats = sessions::saved(folder).into_iter().map(|s| Chat {
        source: Source::Claude,
        near: about.named_in(&s.title),
        file: sessions::file(folder, &s.id),
        id: s.id,
        title: s.title,
        folder: folder.into(),
        last_used: s.last_used,
    });
    sorted(chats.collect())
}

fn sorted(mut chats: Vec<Chat>) -> Vec<Chat> {
    chats.sort_by_key(|c| (!c.near, std::cmp::Reverse(c.last_used)));
    chats
}

/// Tells whether a chat is about a project.
struct About {
    folder: PathBuf,
    names: Vec<String>,
}

fn plain(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

impl About {
    fn new(project: &Path, also: &str) -> Self {
        let folder = project.file_name().unwrap_or_default().to_string_lossy();
        let names = [folder.as_ref(), also].map(|n| plain(n).replace("insomnium", ""));
        // Two letters would be in every chat.
        Self { folder: project.into(), names: names.into_iter().filter(|n| n.len() > 2).collect() }
    }

    fn named_in(&self, text: &str) -> bool {
        let text = plain(text);
        self.names.iter().any(|n| text.contains(n))
    }
}

#[cfg(test)]
mod tests {
    use super::About;

    #[test]
    fn knows_what_a_chat_is_about() {
        let a = About::new("F:/Worlds/AlienInSomnium".as_ref(), "Alien: Isolation");
        assert!(a.named_in("GAME: alien isolation. Work on") && a.named_in("the Alien world") && !a.named_in("Portal in Somnium"));
        assert!(!About::new("F:/Worlds/McInSomnium".as_ref(), "").named_in("mcp servers"));
    }
}
