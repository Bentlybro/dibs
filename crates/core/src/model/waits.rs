use std::collections::HashSet;

use super::{Card, Status};

/// The unfinished cards that `card` comes right after. Ones that those already
/// wait for are left out: they are done by then anyway.
pub fn waits_for(card: &Card, all: &[Card]) -> Vec<i64> {
    let open = |id: &i64| all.iter().find(|c| c.id == *id && c.status != Status::Done);
    let direct: Vec<&Card> = card.depends_on.iter().filter_map(open).collect();
    let mut earlier = HashSet::new();
    let mut next: Vec<i64> = direct.iter().flat_map(|c| c.depends_on.iter().copied()).collect();
    while let Some(id) = next.pop() {
        if let Some(c) = open(&id)
            && earlier.insert(id)
        {
            next.extend(&c.depends_on);
        }
    }
    let last: Vec<i64> = direct.iter().map(|c| c.id).filter(|id| !earlier.contains(id)).collect();
    // Cards that wait for each other: hide nothing.
    if last.is_empty() { direct.iter().map(|c| c.id).collect() } else { last }
}
