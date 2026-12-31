//! One reply from the planner behind the box in the window.

use std::sync::atomic::Ordering;

use dibs_core::{ChatLine, Speaker, Store, images, steps};

use crate::{
    command::{self, Session},
    leash::Leash,
    pipe,
    stream::Item,
};

/// Send everything you wrote since last time and put the answer in the chat.
/// `status` is told what the planner is doing meanwhile.
pub fn reply(store: &Store, project: i64, leash: &Leash, status: impl Fn(&str)) -> anyhow::Result<()> {
    let waiting: Vec<ChatLine> = store.chat(project)?.into_iter().filter(|l| !l.sent).collect();
    let Some(last) = waiting.last().map(|l| l.id) else { return Ok(()) };
    let prompt = waiting.iter().map(|l| images::mention(&l.text, &l.images)).collect::<Vec<_>>().join("\n\n");

    let p = store.project(project)?;
    let session = match p.planner_session.clone() {
        Some(id) if p.planner_fork => Session::Copy(id),
        Some(id) => Session::Resume(id),
        None => Session::New(uuid::Uuid::new_v4().to_string()),
    };
    status("Thinking");
    let (mut started, mut problem) = (false, String::new());
    let exit = pipe::follow(command::chat(&p, &session), prompt, leash, |item| {
        match item {
            Item::Started { session, .. } => {
                started = true;
                store.set_planner_session(project, Some(&session), false)?;
                store.mark_sent(project, last)?;
            }
            Item::Say(text) => store.planner_line(project, Speaker::Planner, &text)?,
            Item::Tool { title, .. } => status(&steps::plain(&title).line()),
            Item::Drafting(words) => status(&words),
            Item::Output { .. } => status("Thinking"),
            Item::Limits(windows) => store.record_usage(windows)?,
            Item::Ended { failed: true, text } => problem = text,
            Item::Ended { .. } => {}
        }
        Ok(())
    });

    let problem = match exit {
        _ if leash.closing.load(Ordering::SeqCst) && !started => return Ok(()),
        _ if leash.closing.load(Ordering::SeqCst) => "dibs closed before the planner was done. Tell it to carry on.".into(),
        _ if leash.stopped.load(Ordering::SeqCst) => "You stopped the planner.".into(),
        Err(e) => format!("{e:#}"),
        Ok(exit) if !exit.ok && problem.is_empty() => exit.errors,
        Ok(_) => problem,
    };
    if !started && !leash.cut() && p.planner_session.is_some() {
        // Your message stays unsent, so it goes to a new session next.
        store.set_planner_session(project, None, false)?;
        return store.planner_line(project, Speaker::Problem, &format!("Could not continue that session, so this is a new one. {problem}"));
    }
    if !started {
        store.mark_sent(project, last)?;
    }
    if started && problem.is_empty() {
        return store.planner_finished(project);
    }
    let problem = if problem.is_empty() { "The planner did not answer.".into() } else { problem };
    store.planner_line(project, Speaker::Problem, &problem)
}
