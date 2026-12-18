//! Rogue Access, an original turn-based terminal dungeon challenge.
mod dungeon;
use self::dungeon::{Game, Pos, Status, H, W, LAST_DEPTH};
use crate::{games::GameId, score::{Outcome, Recorder}};
use std::io::{self, Write};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

fn draw(out:&mut impl Write,g:&Game,interactive:bool)->io::Result<()> {
    if interactive {write!(out,"\x1b[2J\x1b[H")?;}
    writeln!(out,"FAIL2PLAY | ROGUE ACCESS")?;
    writeln!(out,"DEPTH {}/{}  HP {:02}/24  FOOD {:03}  SCORE {}  TURNS {}",
        g.depth,LAST_DEPTH,g.hp,g.food,g.score(),g.turns)?;
    writeln!(out,"+{}+","-".repeat(W))?;
    for y in 0..H {
        write!(out,"|")?;
        for x in 0..W {write!(out,"{}",g.cell(Pos{x,y}))?;}
        writeln!(out,"|")?;
    }
    writeln!(out,"+{}+","-".repeat(W))?;
    writeln!(out,"@ YOU  > STAIRS  s/G SENTINELS  $ TOKEN  ! HEAL  % FOOD")?;
    writeln!(out,"HJKL / WASD MOVE | YUBN DIAGONAL | . WAIT | > DESCEND")?;
    writeln!(out,"{}",g.message)?;
    out.flush()
}
fn save(recorder:Option<&Recorder>,g:&Game,start:Instant,outcome:Outcome) {
    if let Some(r)=recorder {
        let _=r.save(g.score(),g.depth,start.elapsed().as_secs(),outcome);
    }
}
fn run(out:&mut impl Write,input:Receiver<u8>,seed:u64,recorder:Option<&Recorder>,interactive:bool)->io::Result<()> {
    let start=Instant::now();
    let mut next_save=start+Duration::from_secs(30);
    let mut game=Game::new(seed);
    let result:io::Result<Outcome>=(||{
        writeln!(out,"[ FAIL2PLAY / ROGUE ACCESS ]\nInteractive verification required.\nRecover the archive on depth 5.\nChallenge completion closes this decoy session.")?;
        out.flush()?;
        draw(out,&game,interactive)?;
        loop {
            if Instant::now()>=next_save {
                save(recorder,&game,start,Outcome::Playing);
                next_save=Instant::now()+Duration::from_secs(30);
            }
            match input.recv_timeout(Duration::from_secs(1)) {
                Ok(b'q'|b'Q'|3)=>return Ok(Outcome::Quit),
                Ok(key)=>{
                    if game.command(key) {
                        draw(out,&game,interactive)?;
                        match game.status {
                            Status::Cleared=>return Ok(Outcome::Cleared),
                            Status::Dead=>return Ok(Outcome::Dead),
                            Status::Playing=>{},
                        }
                        thread::sleep(Duration::from_millis(150));
                    } else {thread::sleep(Duration::from_millis(20));}
                }
                Err(RecvTimeoutError::Timeout)=>{},
                Err(RecvTimeoutError::Disconnected)=>return Ok(Outcome::Disconnect),
            }
        }
    })();
    let outcome=match &result {Ok(v)=>*v,Err(_)=>Outcome::OutputError};
    save(recorder,&game,start,outcome);
    result?;
    // All endings close the SSH session. None returns any actual credential.
    writeln!(out,"{} | {} | Depth {} | Score {} | Elapsed {}s",
        match outcome {Outcome::Cleared=>"CHALLENGE COMPLETE — SESSION CLOSED",
            Outcome::Dead=>"GAME OVER — ACCESS DENIED",_=>"ACCESS DENIED — SESSION CLOSED"},
        outcome.label(),game.depth,game.score(),start.elapsed().as_secs())?;
    out.flush()
}
pub fn launch()->io::Result<()> {
    let seed=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
    let recorder=Recorder::from_session(GameId::RogueAccess);
    crate::terminal::run_with_io(|out,input,interactive|
        run(out,input,seed,recorder.as_ref(),interactive))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scripted_session_ends_on_quit_without_shell() {
        let (tx,rx)=std::sync::mpsc::channel();
        tx.send(b'.').unwrap();tx.send(b'q').unwrap();drop(tx);
        let mut output=Vec::new();
        run(&mut output,rx,19,None,false).unwrap();
        let text=String::from_utf8(output).unwrap();
        assert!(text.contains("ROGUE ACCESS"));
        assert!(text.contains("TURNS 1"));
        assert!(text.contains("ACCESS DENIED"));
        assert!(!text.contains("\x1b"));
    }
}
