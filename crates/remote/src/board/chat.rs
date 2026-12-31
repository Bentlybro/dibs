use dibs_core::ChatLine;
use serde::Serialize;

#[derive(Serialize)]
pub struct LineLook {
    id: i64,
    ts: i64,
    who: &'static str,
    text: String,
    pictures: usize,
    sent: bool,
}

pub fn line(l: ChatLine) -> LineLook {
    LineLook { id: l.id, ts: l.ts, who: l.who.key(), text: l.text, pictures: l.images.len(), sent: l.sent }
}
