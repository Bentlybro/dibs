use std::path::Path;

use anyhow::ensure;
use rusqlite::{OptionalExtension, Row, params};

use super::Store;
use crate::{Mode, Project, claude, dreamport, git, paths};

const COLS: &str = "id, name, path, mode, base_branch, max_workers, running, auto_accept, model, notes,
    planner_session, planner_fork, effort, docs, game";

fn read(r: &Row) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        name: r.get(1)?,
        path: r.get(2)?,
        mode: Mode::parse(&r.get::<_, String>(3)?),
        base_branch: r.get(4)?,
        max_workers: r.get(5)?,
        running: r.get(6)?,
        auto_accept: r.get(7)?,
        model: r.get(8)?,
        notes: r.get(9)?,
        planner_session: r.get(10)?,
        planner_fork: r.get(11)?,
        effort: r.get(12)?,
        docs: r.get(13)?,
        game: r.get(14)?,
    })
}

impl Store {
    pub fn projects(&self) -> anyhow::Result<Vec<Project>> {
        let mut q = self.db.prepare(&format!("SELECT {COLS} FROM projects WHERE hidden=0 ORDER BY name COLLATE NOCASE"))?;
        Ok(q.query_map([], read)?.collect::<Result<_, _>>()?)
    }

    pub fn project(&self, id: i64) -> anyhow::Result<Project> {
        Ok(self.db.query_row(&format!("SELECT {COLS} FROM projects WHERE id = ?1"), [id], read)?)
    }

    pub fn project_at(&self, dir: &Path) -> anyhow::Result<Option<Project>> {
        let path = paths::normalize(dir).to_string_lossy().to_string();
        Ok(self.db.query_row(&format!("SELECT {COLS} FROM projects WHERE path = ?1"), [path], read).optional()?)
    }

    /// The project for this folder, added on first use. It starts paused. One
    /// you removed comes back with all its cards.
    pub fn add_project(&self, dir: &Path) -> anyhow::Result<Project> {
        ensure!(dir.is_dir(), "{} is not a folder", dir.display());
        let dir = paths::normalize(dir);
        if let Some(p) = self.project_at(&dir)? {
            self.db.execute("UPDATE projects SET hidden=0 WHERE id=?1 AND hidden=1", [p.id])?;
            return Ok(p);
        }
        let name = dir.file_name().unwrap_or(dir.as_os_str()).to_string_lossy().to_string();
        let branch = git::current_branch(&dir);
        // Unity's Library folder is huge and the editor has one project open,
        // so those work in place even when they are git repos.
        let unity = dreamport::is_unity(&dir);
        let isolated = !unity && branch.is_some() && git::can_use_worktrees(&dir);
        let mode = if isolated { Mode::Worktree } else { Mode::Shared };
        self.db.execute(
            "INSERT OR IGNORE INTO projects (name, path, mode, base_branch, model, effort) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![name, dir.to_string_lossy(), mode.key(), branch.unwrap_or_default(), claude::DEFAULT_MODEL, claude::DEFAULT_EFFORT],
        )?;
        self.project_at(&dir)?.ok_or_else(|| anyhow::anyhow!("could not add the project"))
    }

    pub fn save_project(&self, p: &Project) -> anyhow::Result<()> {
        if p.mode == Mode::Worktree {
            ensure!(git::can_use_worktrees(Path::new(&p.path)), "Separate copies need a git repo with a commit in it.");
            ensure!(!p.base_branch.trim().is_empty(), "Pick the branch that finished cards merge into.");
        }
        self.db.execute(
            "UPDATE projects SET name=?2, mode=?3, base_branch=?4, max_workers=?5, auto_accept=?6, model=?7, notes=?8, effort=?9, docs=?10, game=?11
             WHERE id=?1",
            params![p.id, p.name, p.mode.key(), p.base_branch.trim(), p.max_workers, p.auto_accept, p.model, p.notes, p.effort, p.docs.trim(), p.game],
        )?;
        Ok(())
    }

    /// Take it off the list and stop its workers. Nothing is deleted.
    pub fn hide_project(&self, project: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE projects SET hidden=1, running=0 WHERE id=?1", [project])?;
        Ok(())
    }

    /// Ask the open window to come to the front, on this project if given.
    pub fn ask_window(&self, project: Option<i64>) -> anyhow::Result<()> {
        self.set_setting("show_project", &project.map_or("front".into(), |p| p.to_string()))
    }

    pub fn window_asked(&self) -> anyhow::Result<bool> {
        Ok(self.setting("show_project")?.is_some_and(|v| !v.is_empty()))
    }

    /// What was asked, once: come to the front, and maybe a project to show.
    pub fn take_window_ask(&self) -> anyhow::Result<Option<Option<i64>>> {
        let Some(ask) = self.setting("show_project")?.filter(|v| !v.is_empty()) else { return Ok(None) };
        self.set_setting("show_project", "")?;
        Ok(Some(ask.parse().ok()))
    }

    pub fn set_running(&self, project: i64, on: bool) -> anyhow::Result<()> {
        self.db.execute("UPDATE projects SET running=?2 WHERE id=?1", params![project, on])?;
        Ok(())
    }
}
