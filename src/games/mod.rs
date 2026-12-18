//! Compile-time allowlist of installed game adapters.
mod block_tarpit;

use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    BlockTarpit,
}
impl GameId {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "block-tarpit" => Some(Self::BlockTarpit),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::BlockTarpit => "block-tarpit",
        }
    }
}

pub fn launch(game: GameId) -> io::Result<()> {
    // Direct function call. Never run a user-supplied command or executable.
    match game {
        GameId::BlockTarpit => block_tarpit::launch(),
    }
}
