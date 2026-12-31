//! Starts a Dreamport: a Unity world that reads a game the player owns. This
//! sets up the project and gives the planner its first message. What agents
//! must know about Dreamports is in the runner's prompts.

use std::path::{Path, PathBuf};

use anyhow::ensure;

use crate::{Mode, Project, Store, paths, sessions};

const DOCS: &str = "dreamport_docs";
const WORLDS: &str = "dreamport_worlds";

pub struct Start {
    pub name: String,
    /// The folder the game is installed in.
    pub game: PathBuf,
    pub folder: PathBuf,
    /// Your own guides, if you have any.
    pub docs: Option<PathBuf>,
    /// Anything else you want to say about it.
    pub extra: String,
    /// A Claude session to carry on as the planner, in a copy.
    pub session: Option<String>,
}

/// A Unity project you already have.
pub struct World {
    pub name: String,
    pub path: PathBuf,
    /// When you last used Claude in it.
    pub last_used: Option<i64>,
}

/// The Unity projects in this folder, the ones you used Claude in last first.
pub fn worlds_in(dir: &Path) -> Vec<World> {
    let dirs = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| is_unity(p));
    let mut found: Vec<World> = dirs
        .map(|path| World {
            name: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            last_used: sessions::last_used(&path),
            path,
        })
        .collect();
    found.sort_by_key(|w| (std::cmp::Reverse(w.last_used), w.name.to_lowercase()));
    found
}

pub fn is_unity(dir: &Path) -> bool {
    dir.join("ProjectSettings").is_dir() && dir.join("Assets").is_dir()
}

fn is_empty(dir: &Path) -> bool {
    std::fs::read_dir(dir).map_or(true, |mut d| d.next().is_none())
}

/// "Half-Life 2" -> "HalfLife2InSomnium".
fn folder_name(game: &str) -> String {
    let words = game.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’').filter(|w| !w.is_empty());
    let mut name = String::new();
    for w in words {
        let mut letters = w.chars().filter(|c| c.is_alphanumeric());
        name.extend(letters.next().into_iter().flat_map(char::to_uppercase));
        name.extend(letters);
    }
    name + "InSomnium"
}

/// Where the project goes when you pick `dir`: an empty folder or a Unity
/// project is taken as it is, and any other folder gets a new one inside.
pub fn folder_for(dir: &Path, game: &str) -> PathBuf {
    if is_unity(dir) || is_empty(dir) { dir.into() } else { dir.join(folder_name(game)) }
}

impl Store {
    /// The guides you used last time, or the ones another project uses.
    pub fn dreamport_docs(&self) -> anyhow::Result<Option<PathBuf>> {
        let saved = self.setting(DOCS)?.map(PathBuf::from);
        let used = self.projects()?.into_iter().filter(|p| !p.game.is_empty() && !p.docs.is_empty()).map(|p| PathBuf::from(p.docs));
        Ok(saved.into_iter().chain(used).find(|d| d.is_dir()))
    }

    /// The folder your worlds are in.
    pub fn dreamport_worlds(&self) -> anyhow::Result<Option<PathBuf>> {
        let saved = self.setting(WORLDS)?.map(PathBuf::from);
        let docs = self.dreamport_docs()?;
        let used = self.projects()?.into_iter().filter(|p| docs.as_deref().is_some_and(|d| Path::new(&p.docs) == d));
        let beside = used.filter_map(|p| Path::new(&p.path).parent().map(Path::to_path_buf));
        Ok(saved.into_iter().chain(beside).find(|d| d.is_dir()))
    }

    /// Make or open the project and ask the planner for cards. It starts paused.
    pub fn start_dreamport(&self, s: &Start) -> anyhow::Result<Project> {
        ensure!(s.game.is_dir(), "The game folder {} can't be opened.", s.game.display());
        if let Some(docs) = &s.docs {
            ensure!(docs.is_dir(), "The docs folder {} can't be opened.", docs.display());
        }
        ensure!(is_unity(&s.folder) || is_empty(&s.folder), "{} has other files in it. Pick an empty folder or a Unity project.", s.folder.display());
        ensure!(!s.folder.starts_with(&s.game) && !s.docs.as_ref().is_some_and(|d| s.folder.starts_with(d)), "Keep the project outside the game and the docs.");
        let fresh = !is_unity(&s.folder);
        std::fs::create_dir_all(&s.folder)?;

        let new = self.project_at(&s.folder)?.is_none();
        let mut p = self.add_project(&s.folder)?;
        if new {
            p.name = s.name.clone();
        }
        // One Unity editor, so one worker, in the folder itself.
        p.mode = Mode::Shared;
        p.game = s.game.to_string_lossy().into();
        if let Some(docs) = &s.docs {
            p.docs = paths::normalize(docs).to_string_lossy().into();
            self.set_setting(DOCS, &p.docs)?;
        }
        self.save_project(&p)?;
        if let Some(worlds) = Path::new(&p.path).parent() {
            self.set_setting(WORLDS, &worlds.to_string_lossy())?;
        }
        if s.session.is_some() {
            self.restart_chat(p.id, s.session.as_deref())?;
        }
        self.tell_planner(p.id, &first_message(s, fresh), &[])?;
        self.project(p.id)
    }
}

fn first_message(s: &Start, fresh: bool) -> String {
    let job = if fresh {
        "This is a new Dreamport and the project folder is empty. Read up, look at the game, then fill the board with the cards to build it."
    } else {
        "This Dreamport already has a project. Look at the docs, the game and the project as it is now, then fill the board with the cards for what is left."
    };
    let extra = match s.extra.trim() {
        "" => String::new(),
        words => format!("\n\n{words}"),
    };
    let hello = match s.session {
        Some(_) => "This session is now the planner on the dibs board: you plan, and separate Claude workers build. \
            They never see this chat, so go back through it and put where things stand, what I decided and what already failed on the cards.\n\n",
        None => "",
    };
    format!("{hello}Plan the Dreamport for {}. {job}{extra}", s.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_up_the_project_and_asks_the_planner() {
        let dir = std::env::temp_dir().join(format!("dibs-dreamport-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (docs, game, worlds) = (dir.join("docs"), dir.join("game"), dir.join("Worlds"));
        for d in [&docs, &game, &worlds.join("Other")] {
            std::fs::create_dir_all(d).unwrap();
        }
        let store = Store::open(&dir.join("board.db")).unwrap();
        assert_eq!((store.dreamport_docs().unwrap(), store.dreamport_worlds().unwrap()), (None, None));

        let name = "Mirror's Edge: 2nd run";
        let folder = folder_for(&worlds, name);
        assert_eq!(folder, worlds.join("MirrorsEdge2ndRunInSomnium"));
        assert_eq!(folder_for(&worlds.join("Other"), name), worlds.join("Other"), "an empty folder is taken as it is");
        let mut s = Start { name: name.into(), game, folder, docs: Some(docs), extra: "Co-op first.".into(), session: None };

        let p = store.start_dreamport(&s).unwrap();
        assert_eq!((p.name.as_str(), p.mode, p.running), (name, Mode::Shared, false));
        assert!(p.game.ends_with("game") && p.docs.ends_with("docs"));
        let said = store.chat(p.id).unwrap().pop().unwrap().text;
        assert!(said.contains(name) && said.contains("folder is empty") && said.ends_with("Co-op first."), "{said}");
        assert_eq!(store.dreamport_worlds().unwrap(), Some(paths::normalize(&worlds)));

        // Again, now that Unity made a project there.
        for d in ["Assets", "ProjectSettings"] {
            std::fs::create_dir_all(s.folder.join(d)).unwrap();
        }
        assert_eq!(worlds_in(&worlds).iter().map(|w| w.path.clone()).collect::<Vec<_>>(), [s.folder.clone()]);
        s.session = Some("abc".into());
        let again = store.start_dreamport(&s).unwrap();
        assert_eq!((again.id, again.planner_session.as_deref(), again.planner_fork), (p.id, Some("abc"), true));
        assert_eq!(store.chat(p.id).unwrap().len(), 1, "that session has its own story");
        assert!(store.chat(p.id).unwrap().pop().unwrap().text.contains("already has a project"));

        s.docs = None;
        assert!(store.start_dreamport(&s).unwrap().docs.ends_with("docs"), "leaving them out changes nothing");
        s.folder = worlds.join("Another");
        assert_eq!(store.start_dreamport(&s).unwrap().docs, "", "you can do without docs");

        s.folder = worlds;
        assert!(store.start_dreamport(&s).is_err(), "never a folder full of other things");
        s.folder = s.game.join("new");
        assert!(store.start_dreamport(&s).is_err() && !s.folder.exists(), "never inside the game");
        drop(store);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
