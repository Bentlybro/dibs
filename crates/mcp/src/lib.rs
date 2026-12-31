//! The board's MCP server. Claude starts one per session over stdio, with a
//! role that decides which tools it gets.

mod protocol;
mod render;
mod role;
mod tools;

pub use protocol::serve;
pub use render::board as board_text;
pub use role::Role;
