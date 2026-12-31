//! A copy of the board for drawing, reloaded only when the file changes.

use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

use dibs_core::{
    Card, ChatLine, Event, Phone, Project, Question, Status, Store, git,
    snapshot::{Open, Planning, Snapshot},
    usage::Usage,
    waits_for,
};

#[derive(Default)]
pub struct BoardData {
    pub projects: Vec<Project>,
    /// Cards of the open project.
    pub cards: Vec<Card>,
    /// Cards of every project.
    pub all: HashMap<i64, Vec<Card>>,
    /// What the planner of each project wants to know.
    pub questions: HashMap<i64, Vec<Question>>,
    /// Showing every project instead of one board.
    pub overview: bool,
    pub events: Vec<Event>,
    pub chat: Vec<ChatLine>,
    /// Every busy planner and what it is doing.
    pub planners: HashMap<i64, Planning>,
    /// What each working card last said it was doing.
    pub notes: HashMap<i64, String>,
    /// What the agent on each of those is doing this moment.
    steps: HashMap<i64, String>,
    /// Lines of the selected card's diff, once asked for.
    pub diff: Option<Vec<String>>,
    pub phones: Vec<Phone>,
    pub usage: Usage,
    pub pause_at: i64,
    pub live: HashSet<i64>,
    /// Cards you picked to move or archive together.
    pub marked: HashSet<i64>,
    /// Where a Shift+click starts from.
    mark_from: Option<i64>,
    /// Columns you folded away yourself.
    folded: HashSet<String>,
    current: Option<i64>,
    selected: Option<i64>,
    seen: Option<i64>,
}

/// Kept with the folded columns.
const SIDEBAR: &str = "sidebar";

/// What changed that the person may want to know about.
#[derive(Default)]
pub struct News {
    pub needs_you: bool,
    /// `dibs open` was run somewhere: come to the front.
    pub show: bool,
    /// It was run in a project whose planner has no chat yet.
    pub fresh: bool,
}

impl BoardData {
    /// For a board on another PC.
    pub fn far() -> Self {
        Self { overview: true, ..Default::default() }
    }

    pub fn new(store: &Store) -> Self {
        let last = store.setting("last_project").ok().flatten().and_then(|v| v.parse().ok());
        let folded = store.setting("folded").ok().flatten().unwrap_or_default();
        let folded = folded.split(',').filter(|s| !s.is_empty()).map(Into::into).collect();
        Self { current: last, overview: true, folded, ..Default::default() }
    }

    pub fn project(&self) -> Option<&Project> {
        self.projects.iter().find(|p| Some(p.id) == self.current)
    }

    pub fn selected_card(&self) -> Option<&Card> {
        self.cards.iter().find(|c| Some(c.id) == self.selected)
    }

    /// Where the box sends to while every project is on screen.
    pub fn aim(&mut self, store: &Store, id: i64) -> anyhow::Result<()> {
        self.point(id);
        self.stale();
        store.set_setting("last_project", &id.to_string())
    }

    /// What the open project's planner is doing, while it is busy.
    pub fn planner(&self) -> Option<&Planning> {
        self.planners.get(&self.current?)
    }

    pub fn step(&self, card: i64) -> &str {
        self.steps.get(&card).map_or("Starting", String::as_str)
    }

    pub fn can_mark(c: &Card) -> bool {
        matches!(c.status, Status::Idea | Status::Todo | Status::Done)
    }

    /// Pick or drop one card, or with `range` pick all from the last one to here.
    pub fn mark(&mut self, card: i64, range: bool) {
        let column = self.cards.iter().find(|c| c.id == card).map(|c| self.in_column(c.status)).unwrap_or_default();
        let place = |id: i64| column.iter().position(|c| c.id == id);
        let between = match (range, self.mark_from.and_then(place), place(card)) {
            (true, Some(a), Some(b)) => column[a.min(b)..=a.max(b)].iter().map(|c| c.id).collect(),
            _ => Vec::new(),
        };
        if !between.is_empty() {
            self.marked.extend(between);
        } else if !self.marked.remove(&card) {
            self.marked.insert(card);
        }
        self.mark_from = Some(card);
    }

    /// Move every picked card that can go there. One that a worker took in the
    /// meantime doesn't hold up the rest.
    pub fn move_marked(&mut self, store: &Store, to: Status) -> anyhow::Result<()> {
        let moved = store.move_together(&self.marked.iter().copied().collect::<Vec<_>>(), to);
        self.marked.clear();
        moved
    }

    pub fn sidebar_hidden(&self) -> bool {
        self.folded.contains(SIDEBAR)
    }

    pub fn toggle_sidebar(&mut self, store: &Store) -> anyhow::Result<()> {
        self.toggle(store, SIDEBAR)
    }

    pub fn fold(&mut self, store: &Store, s: Status) -> anyhow::Result<()> {
        self.toggle(store, s.key())
    }

    /// Fold a column, or open it again, until dibs closes.
    pub fn flip(&mut self, key: &str) {
        if !self.folded.remove(key) {
            self.folded.insert(key.into());
        }
    }

    fn toggle(&mut self, store: &Store, key: &str) -> anyhow::Result<()> {
        self.flip(key);
        store.set_setting("folded", &self.folded.iter().cloned().collect::<Vec<_>>().join(","))
    }

    /// Folded by you, or empty with nothing to say. Doing stays: "nobody is
    /// working" is worth knowing.
    pub fn is_folded(&self, s: Status) -> bool {
        let asked = s == Status::NeedsYou && self.current.is_some_and(|p| !self.asked(p).is_empty());
        let empty = !asked && !self.cards.iter().any(|c| c.status == s);
        self.folded.contains(s.key()) || (empty && s != Status::Doing && !self.cards.is_empty())
    }

    pub fn open_project(&mut self, store: &Store, id: i64) -> anyhow::Result<()> {
        self.go(id);
        store.set_setting("last_project", &id.to_string())
    }

    /// Show this project's board.
    pub fn go(&mut self, id: i64) {
        self.marked.clear();
        self.overview = false;
        self.point(id);
        self.select(None);
    }

    /// Make this the project the box sends to.
    pub fn point(&mut self, id: i64) {
        if self.current != Some(id) {
            self.current = Some(id);
            self.chat.clear();
        }
        self.settle();
    }

    /// What is on screen: the project, and its open card.
    pub fn open(&self) -> (Option<i64>, Option<i64>) {
        (self.current, self.selected)
    }

    pub fn select(&mut self, card: Option<i64>) {
        self.selected = card;
        self.events.clear();
        self.diff = None;
        self.stale();
    }

    /// Our own writes don't show up as changes, so say so.
    pub fn stale(&mut self) {
        self.seen = None;
    }

    pub fn refresh(&mut self, store: &Store) -> anyhow::Result<News> {
        let version = store.data_version();
        if self.seen == Some(version) {
            return Ok(News::default());
        }
        let mut news = News::default();
        let mut opened = false;
        if let Some(project) = store.take_window_ask()? {
            if let Some(id) = project {
                opened = true;
                self.open_project(store, id)?;
            }
            news.show = true;
        }
        if !store.projects()?.iter().any(|p| Some(p.id) == self.current) {
            self.current = store.projects()?.first().map(|p| p.id);
        }
        let after = self.events.last().map_or(0, |e| e.id);
        let snapshot = Snapshot::read(store, Open { project: self.current, card: self.selected, after })?;
        news.needs_you = self.take(snapshot);
        self.phones = store.phones()?;
        news.fresh = opened && self.chat.is_empty() && self.project().is_some_and(|p| p.planner_session.is_none());
        self.seen = Some(version);
        Ok(news)
    }

    /// Draw this from now on. True if something new needs you.
    pub fn take(&mut self, s: Snapshot) -> bool {
        let waiting = |all: &HashMap<i64, Vec<Card>>| -> HashSet<i64> {
            all.values().flatten().filter(|c| c.status == Status::NeedsYou).map(|c| c.id).collect()
        };
        let ids = |q: &HashMap<i64, Vec<Question>>| -> HashSet<i64> { q.values().flatten().map(|q| q.id).collect() };
        let (called, asked) = (waiting(&self.all), ids(&self.questions));
        self.all = s.projects.iter().map(|p| (p.id, Vec::new())).collect();
        self.questions = s.projects.iter().map(|p| (p.id, Vec::new())).collect();
        for c in s.cards {
            self.all.entry(c.project_id).or_default().push(c);
        }
        for q in s.questions {
            self.questions.entry(q.project_id).or_default().push(q);
        }
        self.projects = s.projects;
        if self.project().is_none() {
            self.current = self.projects.first().map(|p| p.id);
        }
        self.usage = s.usage;
        self.pause_at = s.pause_at;
        self.chat = s.chat;
        self.notes = s.notes.into_iter().collect();
        self.steps = s.steps.into_iter().collect();
        self.events.extend(s.events);
        self.settle();
        !waiting(&self.all).is_subset(&called) || !ids(&self.questions).is_subset(&asked)
    }

    /// Bring what belongs to the open project in line with it.
    fn settle(&mut self) {
        self.cards = self.current.and_then(|p| self.all.get(&p)).cloned().unwrap_or_default();
        let markable: HashSet<i64> = self.cards.iter().filter(|c| Self::can_mark(c)).map(|c| c.id).collect();
        self.marked.retain(|id| markable.contains(id));
    }

    pub fn load_diff(&mut self) -> anyhow::Result<()> {
        let (Some(p), Some(c)) = (self.project(), self.selected_card()) else { return Ok(()) };
        let text = match (&c.base_commit, &c.head_commit) {
            (Some(b), Some(h)) => git::diff_text(Path::new(&p.path), b, h)?,
            _ => String::new(),
        };
        self.diff = Some(text.lines().map(|l| l.replace('\t', "    ")).collect());
        Ok(())
    }

    pub fn in_column(&self, s: Status) -> Vec<&Card> {
        let mut v: Vec<_> = self.cards.iter().filter(|c| c.status == s).collect();
        if s == Status::Done {
            v.sort_by_key(|c| std::cmp::Reverse(c.updated));
        }
        v
    }

    /// How many things need you, in every project.
    pub fn calls(&self) -> usize {
        self.projects.iter().map(|p| self.needs_you(p.id)).sum()
    }

    /// Cards that wait for you, and questions from the planner.
    pub fn needs_you(&self, project: i64) -> usize {
        self.count(project, Status::NeedsYou) + self.asked(project).len()
    }

    pub fn asked(&self, project: i64) -> &[Question] {
        self.questions.get(&project).map_or(&[], Vec::as_slice)
    }

    pub fn count(&self, project: i64, s: Status) -> usize {
        self.all.get(&project).into_iter().flatten().filter(|c| c.status == s).count()
    }

    pub fn is_running(&self, project: i64) -> bool {
        self.projects.iter().any(|p| p.id == project && p.running)
    }

    /// Cards this one comes right after that aren't done yet.
    pub fn blockers(&self, c: &Card) -> Vec<i64> {
        waits_for(c, self.all.get(&c.project_id).map_or(&[][..], Vec::as_slice))
    }
}
