use rusqlite::{Connection, TransactionBehavior};

/// Each entry moves the file one version up. Never edit an old one; add a new one.
const STEPS: &[&str] = &["
CREATE TABLE projects (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    path TEXT NOT NULL UNIQUE COLLATE NOCASE,
    mode TEXT NOT NULL,
    base_branch TEXT NOT NULL DEFAULT '',
    max_workers INTEGER NOT NULL DEFAULT 1,
    running INTEGER NOT NULL DEFAULT 0,
    auto_accept INTEGER NOT NULL DEFAULT 0,
    model TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT ''
);
CREATE TABLE cards (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER NOT NULL REFERENCES projects(id),
    title TEXT NOT NULL,
    body TEXT NOT NULL DEFAULT '',
    done_when TEXT NOT NULL DEFAULT '',
    priority INTEGER NOT NULL DEFAULT 2,
    status TEXT NOT NULL,
    phase TEXT NOT NULL DEFAULT 'work',
    reason TEXT,
    uses TEXT NOT NULL DEFAULT '',
    session_id TEXT,
    next_prompt TEXT,
    report_kind TEXT,
    report_text TEXT,
    summary TEXT NOT NULL DEFAULT '',
    check_notes TEXT NOT NULL DEFAULT '',
    branch TEXT,
    worktree TEXT,
    base_commit TEXT,
    head_commit TEXT,
    nudges INTEGER NOT NULL DEFAULT 0,
    bounces INTEGER NOT NULL DEFAULT 0,
    retry_at INTEGER NOT NULL DEFAULT 0,
    created INTEGER NOT NULL,
    updated INTEGER NOT NULL
);
CREATE INDEX cards_by_project ON cards(project_id, status);
CREATE TABLE card_deps (
    card_id INTEGER NOT NULL REFERENCES cards(id),
    needs_id INTEGER NOT NULL REFERENCES cards(id),
    PRIMARY KEY (card_id, needs_id)
);
CREATE TABLE events (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    card_id INTEGER NOT NULL REFERENCES cards(id),
    ts INTEGER NOT NULL,
    kind TEXT NOT NULL,
    who TEXT NOT NULL,
    title TEXT NOT NULL,
    body TEXT NOT NULL DEFAULT ''
);
CREATE INDEX events_by_card ON events(card_id, id);
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
", "
ALTER TABLE cards ADD COLUMN lines_added INTEGER NOT NULL DEFAULT 0;
ALTER TABLE cards ADD COLUMN lines_removed INTEGER NOT NULL DEFAULT 0;
", "
ALTER TABLE projects ADD COLUMN planner_session TEXT;
ALTER TABLE projects ADD COLUMN planner_fork INTEGER NOT NULL DEFAULT 0;
ALTER TABLE cards ADD COLUMN images TEXT NOT NULL DEFAULT '';
ALTER TABLE cards ADD COLUMN held INTEGER NOT NULL DEFAULT 0;
ALTER TABLE cards ADD COLUMN in_place INTEGER NOT NULL DEFAULT 0;
CREATE TABLE chat (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER NOT NULL REFERENCES projects(id),
    ts INTEGER NOT NULL,
    who TEXT NOT NULL,
    text TEXT NOT NULL,
    images TEXT NOT NULL DEFAULT '',
    sent INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX chat_by_project ON chat(project_id, id);
", "
ALTER TABLE cards ADD COLUMN merge_problem TEXT NOT NULL DEFAULT '';
", "
ALTER TABLE projects ADD COLUMN effort TEXT NOT NULL DEFAULT 'medium';
UPDATE projects SET model = CASE model
    WHEN '' THEN 'claude-opus-5-6'
    WHEN 'opus' THEN 'claude-opus-5-6'
    WHEN 'sonnet' THEN 'claude-sonnet-5-6'
    WHEN 'haiku' THEN 'claude-haiku-5-5'
    WHEN 'fable' THEN 'claude-fable-5-2'
    ELSE model END;
", "
CREATE TABLE phones (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    last_seen INTEGER NOT NULL
);
CREATE TABLE phone_requests (key TEXT PRIMARY KEY, ts INTEGER NOT NULL);
", "
ALTER TABLE projects ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0;
", "
ALTER TABLE projects ADD COLUMN docs TEXT NOT NULL DEFAULT '';
ALTER TABLE cards ADD COLUMN said TEXT NOT NULL DEFAULT '';
ALTER TABLE cards ADD COLUMN guides TEXT NOT NULL DEFAULT '';
", "
ALTER TABLE cards ADD COLUMN background TEXT NOT NULL DEFAULT '';
", "
ALTER TABLE projects ADD COLUMN game TEXT NOT NULL DEFAULT '';
", "
CREATE TABLE questions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    project_id INTEGER NOT NULL REFERENCES projects(id),
    ts INTEGER NOT NULL,
    text TEXT NOT NULL,
    choices TEXT NOT NULL DEFAULT '',
    answer TEXT
);
CREATE INDEX questions_by_project ON questions(project_id, id);
", "
ALTER TABLE cards ADD COLUMN try_out INTEGER NOT NULL DEFAULT 0;
"];

pub fn migrate(db: &mut Connection) -> anyhow::Result<()> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let at: usize = tx.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))? as usize;
    anyhow::ensure!(at <= STEPS.len(), "This board was made by a newer version of dibs.");
    for step in &STEPS[at..] {
        // On Linux, `Game` and `game` are two folders.
        let step = if cfg!(windows) { step.to_string() } else { step.replace("UNIQUE COLLATE NOCASE", "UNIQUE") };
        tx.execute_batch(&step)?;
    }
    if at < STEPS.len() {
        tx.pragma_update(None, "user_version", STEPS.len() as i64)?;
    }
    tx.commit()?;
    Ok(())
}
