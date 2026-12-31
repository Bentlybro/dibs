//! The games Steam has installed on this PC, read from its own small text files.

use std::path::{Path, PathBuf};

use crate::{host, paths};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    pub name: String,
    pub path: PathBuf,
}

/// Things Steam installs next to games.
const NOT_GAMES: &[&str] = &["Steamworks Common Redistributables", "Steam Linux Runtime", "Proton "];

/// Every installed game, by name. Empty without Steam.
pub fn games() -> Vec<Game> {
    let mut games: Vec<Game> = homes().iter().flat_map(|steam| games_in(steam)).collect();
    games.sort_by_key(|g| (g.name.to_lowercase(), g.path.clone()));
    games.dedup();
    games
}

/// Where Steam itself may be.
fn homes() -> Vec<PathBuf> {
    if cfg!(windows) {
        return std::env::var_os("ProgramFiles(x86)").map(|p| Path::new(&p).join("Steam")).into_iter().collect();
    }
    // Its own installer, Debian's package, Flatpak and Snap.
    [".local/share/Steam", ".steam/debian-installation", ".var/app/com.valvesoftware.Steam/.local/share/Steam", "snap/steam/common/.local/share/Steam"]
        .map(|p| host::user_home().join(p))
        .into_iter()
        .filter(|p| p.is_dir())
        .collect()
}

fn games_in(steam: &Path) -> Vec<Game> {
    let list = std::fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let mut libraries: Vec<PathBuf> = values(&list, "path").map(PathBuf::from).collect();
    libraries.push(steam.into());
    let mut games: Vec<Game> = libraries.iter().flat_map(|l| installed(&l.join("steamapps"))).collect();
    games.sort_by_key(|g| (g.name.to_lowercase(), g.path.clone()));
    games.dedup();
    games
}

fn installed(steamapps: &Path) -> Vec<Game> {
    let files = std::fs::read_dir(steamapps).into_iter().flatten().flatten().map(|e| e.path());
    files.filter(|f| f.extension().is_some_and(|x| x == "acf")).filter_map(|f| read(steamapps, &f)).collect()
}

fn read(steamapps: &Path, manifest: &Path) -> Option<Game> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let name = values(&text, "name").next()?;
    let path = steamapps.join("common").join(values(&text, "installdir").next()?);
    let game = path.is_dir() && !NOT_GAMES.iter().any(|n| name.starts_with(n));
    game.then(|| Game { name, path: paths::normalize(&path) })
}

/// Steam writes one `"key"  "value"` a line.
fn values<'a>(text: &'a str, key: &'a str) -> impl Iterator<Item = String> + 'a {
    text.lines().filter_map(move |l| {
        let mut parts = l.trim().splitn(5, '"');
        let (_, k, _, v) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        k.eq_ignore_ascii_case(key).then(|| v.replace(r"\\", r"\"))
    })
}

/// The game a picked folder or .exe belongs to. In a Steam library that is the
/// game's top folder, however deep the .exe is.
pub fn game_at(picked: &Path, known: &[Game]) -> Game {
    let picked = paths::normalize(picked);
    if let Some(g) = known.iter().find(|g| picked.starts_with(&g.path)) {
        return g.clone();
    }
    let path = if picked.is_file() { picked.parent().unwrap_or(&picked).to_path_buf() } else { picked };
    let name = path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into_owned();
    Game { name, path }
}

/// The game a project like "PortalInSomnium" is probably for.
pub fn guess<'a>(project: &str, known: &'a [Game]) -> Option<&'a Game> {
    let plain = |s: &str| s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect::<String>();
    let project = plain(project).replace("insomnium", "");
    let games = || known.iter().map(|g| (plain(&g.name), g));
    games().find(|(n, _)| *n == project).or_else(|| games().filter(|(n, _)| project.len() > 3 && n.starts_with(&project)).min_by_key(|(n, _)| n.len())).map(|(_, g)| g)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_installed_games() {
        let dir = std::env::temp_dir().join(format!("dibs-steam-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (steam, second) = (dir.join("Steam"), dir.join("Second"));
        let add = |lib: &Path, id: u32, name: &str, folder: &str, there: bool| {
            let apps = lib.join("steamapps");
            std::fs::create_dir_all(apps.join("common")).unwrap();
            if there {
                std::fs::create_dir_all(apps.join("common").join(folder).join("bin/x64")).unwrap();
            }
            let text = format!("\"AppState\"\n{{\n\t\"appid\"\t\t\"{id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"installdir\"\t\t\"{folder}\"\n}}\n");
            std::fs::write(apps.join(format!("appmanifest_{id}.acf")), text).unwrap();
        };
        add(&steam, 1, "Zed: The Game", "zed", true);
        add(&steam, 2, "Steamworks Common Redistributables", "shared", true);
        add(&second, 3, "Alpha", "alpha", true);
        add(&second, 4, "Gone", "gone", false);
        let path = second.to_string_lossy().replace('\\', r"\\");
        std::fs::write(steam.join("steamapps/libraryfolders.vdf"), format!("\t\t\"path\"\t\t\"{path}\"\n\t\t\"path\"\t\t\"Q:\\\\None\"\n")).unwrap();

        let games = games_in(&steam);
        assert_eq!(games.iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["Alpha", "Zed: The Game"]);
        let exe = second.join("steamapps/common/alpha/bin/x64/a.exe");
        std::fs::write(&exe, "").unwrap();
        assert_eq!(game_at(&exe, &games), games[0]);
        let loose = dir.join("Loose Game");
        std::fs::create_dir_all(&loose).unwrap();
        std::fs::write(loose.join("play.exe"), "").unwrap();
        let found = game_at(&loose.join("play.exe"), &games);
        assert_eq!((found.name.as_str(), found.path), ("Loose Game", paths::normalize(&loose)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn guesses_the_game_of_a_project() {
        let known: Vec<_> = ["Portal 2", "Portal", "Command & Conquer 3: Tiberium Wars™", "PEAK"].map(|n| Game { name: n.into(), path: n.into() }).into();
        let name = |p| guess(p, &known).map(|g| g.name.as_str());
        assert_eq!((name("PortalInSomnium"), name("Command & Conquer"), name("PeakInSomnium")), (Some("Portal"), Some(known[2].name.as_str()), Some("PEAK")));
        assert_eq!((name("TLC"), name("P"), name("InSomnium")), (None, None, None));
    }
}
