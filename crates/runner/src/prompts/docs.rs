//! Points an agent at the project's docs folder without making it read it all.

use std::path::Path;

use dibs_core::Project;

/// Files that usually say where everything is.
const FIRST: &[&str] = &["readme.md", "index.md", "start.md", "readme.txt"];
const KINDS: &[&str] = &["md", "txt", "pdf", "html", "rst"];
const LISTED: usize = 40;

/// Empty when the project has no docs folder.
pub fn docs(project: &Project) -> String {
    let dir = project.docs.trim();
    if dir.is_empty() {
        return String::new();
    }
    let Ok(files) = list(Path::new(dir)) else {
        return format!("\n## Docs\nThe docs folder for this project, {dir}, can't be opened right now. Say so to the person before doing anything that depends on it.\n");
    };
    let start = match files.iter().find(|(name, _)| FIRST.contains(&name.to_lowercase().as_str())) {
        Some((name, _)) => format!("Read {} first and follow it to what matters for the job.", Path::new(dir).join(name).display()),
        None => "Pick what matters for the job by name, or search the folder.".into(),
    };
    let names: String = files.iter().take(LISTED).map(|(name, size)| format!("- {name} ({} KB)\n", size.div_ceil(1024))).collect();
    let more = if files.len() > LISTED { "- and more\n" } else { "" };
    format!(
        "\n## Docs\nThe person keeps guides for this project in {dir}. {start} Don't read everything: search the big files for the part you need. \
Where a guide and what the person asked disagree, the person wins; mention it. Leave the docs as they are unless a card says to change them.\n\n\
At the top of that folder, besides any subfolders:\n{names}{more}"
    )
}

fn list(dir: &Path) -> std::io::Result<Vec<(String, u64)>> {
    let mut files: Vec<(String, u64)> = std::fs::read_dir(dir)?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| KINDS.contains(&x.to_string_lossy().to_lowercase().as_str())))
        .filter_map(|e| Some((e.file_name().to_string_lossy().into_owned(), e.metadata().ok().filter(|m| m.is_file())?.len())))
        .collect();
    files.sort();
    Ok(files)
}
