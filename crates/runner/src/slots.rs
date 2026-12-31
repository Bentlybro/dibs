//! Decides which cards may start now. No side effects, so it is easy to test.

use std::collections::HashMap;

use dibs_core::Card;

/// A card that is running right now.
#[derive(Clone, Debug)]
pub struct Busy {
    pub project: i64,
    pub uses: Vec<String>,
}

/// Pick from `ready` (best first) without going over any limit. A program such
/// as Unity can be used by only one card at a time, across all projects.
pub fn pick(ready: &[Card], busy: &HashMap<i64, Busy>, limit: impl Fn(i64) -> i64, total: usize) -> Vec<i64> {
    let mut now = busy.clone();
    let mut chosen = Vec::new();
    for c in ready {
        if now.len() >= total {
            break;
        }
        let in_project = now.values().filter(|b| b.project == c.project_id).count() as i64;
        let clash = now.values().any(|b| b.uses.iter().any(|u| c.uses.contains(u)));
        if now.contains_key(&c.id) || in_project >= limit(c.project_id) || clash {
            continue;
        }
        now.insert(c.id, Busy { project: c.project_id, uses: c.uses.clone() });
        chosen.push(c.id);
    }
    chosen
}

#[cfg(test)]
mod tests {
    use super::*;
    use dibs_core::{NewCard, Store};

    /// Cards given as (uses, project number).
    fn cards(name: &str, list: &[(&str, usize)]) -> Vec<Card> {
        let dir = std::env::temp_dir().join(format!("dibs-slots-{name}-{}", std::process::id()));
        let store = Store::open(&dir.join("board.db")).unwrap();
        let mut made = Vec::new();
        for (uses, n) in list {
            let folder = dir.join(n.to_string());
            std::fs::create_dir_all(&folder).unwrap();
            let p = store.add_project(&folder).unwrap();
            let new = NewCard { title: "x".into(), uses: vec![uses.to_string()], ..Default::default() };
            made.push(store.add_card(p.id, &new, "test").unwrap());
        }
        drop(store);
        std::fs::remove_dir_all(&dir).unwrap();
        made
    }

    #[test]
    fn one_unity_at_a_time_across_projects() {
        let c = cards("unity", &[("unity", 1), ("unity", 2), ("blender", 2), ("", 2)]);
        assert_eq!(pick(&c, &HashMap::new(), |_| 4, 9), [c[0].id, c[2].id, c[3].id]);
    }

    #[test]
    fn limits_hold() {
        let c = cards("limits", &[("", 1), ("", 1), ("", 2), ("", 3)]);
        assert_eq!(pick(&c, &HashMap::new(), |_| 1, 9), [c[0].id, c[2].id, c[3].id]);
        assert_eq!(pick(&c, &HashMap::new(), |_| 4, 2), [c[0].id, c[1].id]);
    }
}
