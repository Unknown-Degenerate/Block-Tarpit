//! Fail2Play: select an installed game once at session start.
mod games;
mod rotation;

use std::io;
use std::time::SystemTime;

fn main() -> io::Result<()> {
    // This schedule is embedded at build time, is not provided by SSH clients,
    // and cannot name a filesystem path or an arbitrary command.
    let schedule = rotation::parse_schedule(include_str!("../rotation.conf"))
        .map_err(|err| io::Error::new(io::ErrorKind::InvalidData, err))?;
    let unix_seconds = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_secs();
    let game = rotation::select_daily(&schedule, unix_seconds)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "empty game schedule"))?;
    // No re-selection within a live session, even across midnight.
    println!("Fail2Play: today's game is {}", game.id());
    games::launch(game)
}
