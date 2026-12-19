//! Compile-time allowlist of installed game adapters.
mod block_tarpit;
mod rogue_access;
mod the_counter;
mod the_depths;
mod nethack;

use std::io;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameId {
    BlockTarpit,
    RogueAccess,
    TheCounter,
    TheDepths,
    NetHack,
}
impl GameId {
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            "block-tarpit" => Some(Self::BlockTarpit),
            "rogue-access" => Some(Self::RogueAccess),
            "the-counter" => Some(Self::TheCounter),
            "the-depths" => Some(Self::TheDepths),
            "nethack" => Some(Self::NetHack),
            _ => None,
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::BlockTarpit => "block-tarpit",
            Self::RogueAccess => "rogue-access",
            Self::TheCounter => "the-counter",
            Self::TheDepths => "the-depths",
            Self::NetHack => "nethack",
        }
    }
}

pub fn launch(game: GameId) -> io::Result<()> {
    // Direct function call. Never run a user-supplied command or executable.
    match game {
        GameId::BlockTarpit => block_tarpit::launch(),
        GameId::RogueAccess => rogue_access::launch(),
        GameId::TheCounter => the_counter::launch(),
        GameId::TheDepths => the_depths::launch(),
        GameId::NetHack => nethack::launch(),
    }
}
