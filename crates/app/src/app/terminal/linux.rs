use std::{io, path::Path, process::Command, thread};

/// Every desktop brings its own terminal. Each with what goes before the
/// command, and the one the person chose first.
const KNOWN: &[(&str, &[&str])] = &[
    ("xdg-terminal-exec", &[]),
    ("x-terminal-emulator", &["-e"]),
    ("gnome-terminal", &["--"]),
    ("kgx", &["--"]),
    ("konsole", &["-e"]),
    ("xfce4-terminal", &["-x"]),
    ("ghostty", &["-e"]),
    ("kitty", &[]),
    ("alacritty", &["-e"]),
    ("foot", &[]),
    ("wezterm", &["start", "--cwd", ".", "--"]),
    ("xterm", &["-e"]),
];

pub fn open(folder: &str, dibs: &Path, args: &[&str]) -> io::Result<()> {
    let yours = std::env::var("TERMINAL").ok().filter(|t| !t.is_empty());
    let yours = yours.as_deref().map(|t| KNOWN.iter().find(|(name, _)| *name == t).copied().unwrap_or((t, &["-e"])));
    for (terminal, before) in yours.into_iter().chain(KNOWN.iter().copied()) {
        match Command::new(terminal).args(before).arg(dibs).args(args).current_dir(folder).spawn() {
            Ok(mut child) => {
                // Linux keeps a finished program around until someone asks how it went.
                thread::spawn(move || child.wait());
                return Ok(());
            }
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "no terminal found; put the name of yours in TERMINAL"))
}
