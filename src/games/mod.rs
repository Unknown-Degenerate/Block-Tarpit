//! Compile-time allowlist of installed game adapters.
mod block_tarpit;
mod rogue_access;

use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    BlockTarpit,
    RogueAccess,
}
impl GameId {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "block-tarpit" => Some(Self::BlockTarpit),
            "rogue-access" => Some(Self::RogueAccess),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::BlockTarpit => "block-tarpit",
            Self::RogueAccess => "rogue-access",
        }
    }
}

pub fn launch(game: GameId) -> io::Result<()> {
    // Direct function call. Never run a user-supplied command or executable.
    match game {
        GameId::BlockTarpit => block_tarpit::launch(),
        GameId::RogueAccess => rogue_access::launch(),
    }
}
