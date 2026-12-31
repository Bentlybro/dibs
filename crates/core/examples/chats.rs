//! Try the chat reader on your own chats:
//! `cargo run -p dibs-core --example chats -- F:/Worlds/Portal [id] [docs folder]`

use std::{path::Path, time::Instant};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let project = Path::new(args.first().map_or(".", String::as_str));
    let (chats, problem) = dibs_core::chats::older(project, "", args.get(2).map(Path::new));
    problem.iter().for_each(|p| println!("{p}"));
    match args.get(1) {
        Some(id) => {
            let chat = chats.iter().find(|c| c.id == *id).expect("no such chat");
            let start = Instant::now();
            let words = dibs_core::chats::read(std::slice::from_ref(chat))?;
            println!("{:?} {words}", start.elapsed());
        }
        None => chats.iter().for_each(|c| println!("{} {} {} | {} | {}", if c.near { "near" } else { "    " }, c.id, dibs_core::time::ago(c.last_used), c.title, c.folder.display())),
    }
    Ok(())
}
