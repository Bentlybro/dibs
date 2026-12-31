/// A phone that may see and use this board.
#[derive(Clone, Debug)]
pub struct Phone {
    pub id: i64,
    pub name: String,
    pub last_seen: i64,
}
