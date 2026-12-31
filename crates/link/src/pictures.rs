//! Pictures on the other PC's cards and chat, kept here once seen.

use std::{
    fs,
    path::{Path, PathBuf},
};

use dibs_core::{
    paths,
    snapshot::{Mirror, Open},
};
use sha2::{Digest, Sha256};

use crate::wire::Wire;

const KINDS: &[&str] = &["png", "jpg", "jpeg", "gif", "webp"];

/// One that isn't here yet.
pub struct Missing {
    ask: String,
    file: PathBuf,
}

impl Missing {
    pub fn fetch(&self, wire: &Wire) -> bool {
        let Ok(bytes) = wire.get(&self.ask) else { return false };
        // Written beside it first, so a half-written picture is never shown.
        let part = self.file.with_extension("part");
        fs::write(&part, bytes).and_then(|()| fs::rename(&part, &self.file)).is_ok()
    }
}

/// Point the open card and chat at our own copies. Gives those still to fetch.
pub fn use_ours(mirror: &mut Mirror, open: Open) -> Vec<Missing> {
    let folder = paths::home().join("far-pictures");
    let _ = fs::create_dir_all(&folder);
    let pc = mirror.pc.clone();
    let mut missing = Vec::new();
    let mut swap = |images: &mut Vec<String>, ask: &dyn Fn(usize) -> String| {
        for (n, image) in images.iter_mut().enumerate() {
            let Some(name) = name(&pc, image) else { continue };
            let file = folder.join(name);
            if !file.is_file() {
                missing.push(Missing { ask: ask(n), file: file.clone() });
            }
            *image = file.to_string_lossy().into_owned();
        }
    };
    if let Some(card) = mirror.board.cards.iter_mut().find(|c| Some(c.id) == open.card) {
        let id = card.id;
        swap(&mut card.images, &|n| format!("/card/{id}/picture/{n}"));
    }
    if let Some(project) = open.project {
        for line in &mut mirror.board.chat {
            let id = line.id;
            swap(&mut line.images, &|n| format!("/project/{project}/line/{id}/picture/{n}"));
        }
    }
    missing
}

/// The same, but leave out pictures that can't be shown.
pub fn without(mut mirror: Mirror, missing: &[Missing]) -> Mirror {
    let here = |image: &String| !missing.iter().any(|m| m.file == Path::new(image));
    mirror.board.cards.iter_mut().for_each(|c| c.images.retain(here));
    mirror.board.chat.iter_mut().for_each(|l| l.images.retain(here));
    mirror
}

/// Its path there names it, so nothing it is called can point elsewhere here.
fn name(pc: &str, image: &str) -> Option<String> {
    let kind = image.rsplit('.').next()?.to_lowercase();
    KINDS.contains(&kind.as_str()).then(|| {
        let hash: String = Sha256::digest(format!("{pc}\n{image}")).iter().take(16).map(|b| format!("{b:02x}")).collect();
        format!("{hash}.{kind}")
    })
}

#[cfg(test)]
mod tests {
    use super::name;

    #[test]
    fn a_name_never_leaves_the_folder() {
        let n = name("vm", "C:/x/../../Shot.PNG").unwrap();
        assert!(n.ends_with(".png") && n.len() == 36 && !n.contains(['/', '\\', ':']));
        assert_ne!(name("vm", "a.png"), name("pc", "a.png"));
        assert_eq!(name("vm", "notes.txt"), None);
    }
}
