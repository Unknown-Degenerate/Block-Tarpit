//! Packet Paddle: original real-time terminal arcade; solo AI and local duels.
mod model;
mod store;

use model::{Game, Side, HALF, HEIGHT, WIDTH, TARGET, TICK_MS};
use store::{Client,View};
use crate::{games::GameId,score::{Outcome,Recorder},terminal};
use std::{io::{self,Write},path::{Path,PathBuf},sync::mpsc::{Receiver,RecvTimeoutError},
    time::{Duration,Instant}};

const TICK:Duration=Duration::from_millis(TICK_MS as u64);
const MENU_LIMIT:Duration=Duration::from_secs(30*60);
const MATCH_LIMIT:Duration=Duration::from_secs(30*60);
const WAIT_LIMIT:Duration=Duration::from_secs(10*60);

fn clear(out:&mut impl Write,interactive:bool)->io::Result<()> {
    if interactive {write!(out,"\x1b[2J\x1b[H")?;}
    Ok(())
}
fn menu(out:&mut impl Write,interactive:bool)->io::Result<()> {
    clear(out,interactive)?;
    writeln!(out,"PACKET PADDLE")?;
    writeln!(out,"Win {} points by returning packets past the opposing paddle.",TARGET)?;
    writeln!(out,"1 SOLO vs AI  |  2 MULTIPLAYER")?;
    writeln!(out,"W/S or K/J or 8/2 or arrows: move  |  Q quit")?;
    out.flush()
}

fn draw(out:&mut impl Write,g:Game,side:Side,room:Option<i64>,interactive:bool)->io::Result<()> {
    clear(out,interactive)?;
    writeln!(out,"PACKET PADDLE")?;
    if let Some(room)=room {writeln!(out,"DUEL ROOM {room} | YOU {}",side.name())?;}
    else {writeln!(out,"SOLO | YOU LEFT | AI RIGHT")?;}
    writeln!(out,"LEFT {} : {} RIGHT | FIRST TO {} | SCORE {}",g.points[0],g.points[1],TARGET,g.score(side))?;
    writeln!(out,"PADDLE ROW {} | LEFT ROW {} | RIGHT ROW {}",g.paddles[side.index()]+1,g.paddles[0]+1,g.paddles[1]+1)?;
    if let Some(winner)=g.winner() {
        writeln!(out,"{} | FINAL RALLY {}",if winner==side{"YOU WIN"}else{"YOU LOSE"},g.rally)?;
    } else if g.serve>0 {writeln!(out,"SERVE {} | RALLY {}",g.serve,g.rally)?;}
    else {writeln!(out,"RALLY {} | RETURNS {}",g.rally,g.returns[side.index()])?;}
    writeln!(out,"+{}+","-".repeat(WIDTH as usize))?;
    for y in 0..HEIGHT {
        write!(out,"|")?;
        for x in 0..WIDTH {
            let cell=if (x,y)==(g.x,g.y) {'o'}
                else if x==0 && (y-g.paddles[0]).abs()<=HALF {'#'}
                else if x==WIDTH-1 && (y-g.paddles[1]).abs()<=HALF {'#'}
                else if x==WIDTH/2 {'·'} else {' '};
            write!(out,"{cell}")?;
        }
        writeln!(out,"|")?;
    }
    writeln!(out,"+{}+","-".repeat(WIDTH as usize))?;
    writeln!(out,"W/S  K/J  8/2  ↑/↓  MOVE | Q QUIT")?;
    out.flush()
}

fn waiting(out:&mut impl Write,room:i64,interactive:bool)->io::Result<()> {
    clear(out,interactive)?;
    writeln!(out,"PACKET PADDLE")?;
    writeln!(out,"WAITING FOR OPPONENT | ROOM {room}")?;
    writeln!(out,"Q QUIT")?;
    out.flush()
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Key { Move(i8), Quit, Ignore }
#[derive(Default)]
struct Keys { escape:u8 }
impl Keys {
    fn feed(&mut self,key:u8)->Key {
        if matches!(key,b'q'|b'Q'|3) {self.escape=0;return Key::Quit;}
        if key==27 {self.escape=1;return Key::Ignore;}
        if self.escape==1 && matches!(key,b'['|b'O') {self.escape=2;return Key::Ignore;}
        let escaped=self.escape==2;self.escape=0;
        if escaped {
            return match key {b'A'=>Key::Move(-1),b'B'=>Key::Move(1),_=>Key::Ignore};
        }
        match key.to_ascii_lowercase() {
            b'w'|b'k'|b'8'=>Key::Move(-1),b's'|b'j'|b'2'=>Key::Move(1),_=>Key::Ignore
        }
    }
}

// Wait until a fixed step deadline, accepting at most one direction per step.
// A maximum of 64 input bytes per step prevents a flood from busy-spinning.
fn collect(input:&Receiver<u8>,keys:&mut Keys,deadline:Instant)->Result<i8,Outcome> {
    let mut direction=0;
    for _ in 0..64 {
        let now=Instant::now();if now>=deadline {return Ok(direction);}
        match input.recv_timeout(deadline.saturating_duration_since(now)) {
            Ok(byte)=>match keys.feed(byte) {
                Key::Quit=>return Err(Outcome::Quit),
                Key::Move(d)=>direction=d,
                Key::Ignore=>{},
            },
            Err(RecvTimeoutError::Timeout)=>return Ok(direction),
            Err(RecvTimeoutError::Disconnected)=>return Err(Outcome::Disconnect),
        }
    }
    std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    Ok(direction)
}
fn storage(_:rusqlite::Error)->io::Error {io::Error::other("paddle arena unavailable")}
fn win(g:Game,side:Side)->Option<Outcome> {
    g.winner().map(|winner|if winner==side {Outcome::Cleared}else{Outcome::Dead})
}

fn run(out:&mut impl Write,input:Receiver<u8>,path:&Path,rec:Option<&Recorder>,interactive:bool)->io::Result<()> {
    run_controlled(out,input,path,rec,interactive,None)
}
fn run_controlled(out:&mut impl Write,input:Receiver<u8>,path:&Path,rec:Option<&Recorder>,
    interactive:bool,mut pilot:Option<&mut crate::benchmark::Pilot>)->io::Result<()> {
    let opened=Instant::now();
    let mut last=None;
    let mut side=Side::Left;
    let result:io::Result<Outcome>=(|| {
        menu(out,interactive)?;
        let menu_deadline=opened+MENU_LIMIT;
        let multiplayer=if let Some(p)=pilot.as_ref(){p.multiplayer}else{loop {
            if Instant::now()>=menu_deadline {return Ok(Outcome::Disconnect);}
            match input.recv_timeout(menu_deadline.saturating_duration_since(Instant::now())) {
                Ok(b'q'|b'Q'|3)=>return Ok(Outcome::Quit),
                Ok(b'1')=>break false,
                Ok(b'2')=>break true,
                Err(_)=>return Ok(Outcome::Disconnect),
                Ok(_)=>std::thread::sleep(Duration::from_millis(25)),
            }
        }};
        let began=Instant::now();
        let mut keys=Keys::default();
        if !multiplayer {
            let mut g=Game::default();
            last=Some(g);draw(out,g,side,None,interactive)?;
            while began.elapsed()<MATCH_LIMIT {
                let direction=if let Some(p)=pilot.as_deref_mut(){
                    p.wait_until(Instant::now()+TICK);if p.expired(){return Ok(Outcome::Quit);}
                    p.count();bot_direction(g,side,p)
                }else{match collect(&input,&mut keys,Instant::now()+TICK){Ok(d)=>d,Err(o)=>return Ok(o)}};

                g.move_paddle(side,direction);g.ai();g.tick();
                if last!=Some(g) {last=Some(g);draw(out,g,side,None,interactive)?;}
                if let Some(o)=win(g,side) {return Ok(o);}
            }
        } else {
            let Some(mut client)=Client::connect(path).map_err(storage)? else {
                writeln!(out,"ALL ARENAS BUSY")?;return Ok(Outcome::Disconnect)
            };
            side=client.side;
            let mut direction=0;let mut previous=None;let mut paired_at=None;
            loop {
                if pilot.as_ref().is_some_and(|p|p.expired()){return Ok(Outcome::Quit);}
                let view=client.poll(direction).map_err(storage)?;
                match view {
                    View::Waiting=>{
                        if previous!=Some(view) {waiting(out,client.room,interactive)?;}
                        if began.elapsed()>=WAIT_LIMIT {return Ok(Outcome::Disconnect);}
                    }
                    View::Active(g)=>{
                        let since=*paired_at.get_or_insert_with(Instant::now);
                        last=Some(g);
                        if previous!=Some(view) {draw(out,g,side,Some(client.room),interactive)?;}
                        if let Some(o)=win(g,side) {return Ok(o);}
                        if since.elapsed()>=MATCH_LIMIT {return Ok(Outcome::Disconnect);}
                    }
                    View::OpponentLeft(g)=>{
                        last=Some(g);writeln!(out,"OPPONENT LEFT | DUEL CLOSED")?;
                        return Ok(Outcome::Disconnect)
                    }
                    View::Expired=>{writeln!(out,"ARENA EXPIRED")?;return Ok(Outcome::Disconnect)}
                }
                previous=Some(view);
                let interval=if view==View::Waiting {Duration::from_millis(250)}else{TICK};
                direction=if let Some(p)=pilot.as_deref_mut(){
                    p.wait_until(Instant::now()+interval);if p.expired(){return Ok(Outcome::Quit);}
                    match view{View::Active(g)=>{p.count();bot_direction(g,side,p)},_=>0}
                }else{match collect(&input,&mut keys,Instant::now()+interval){Ok(d)=>d,Err(o)=>return Ok(o)}};

                if view==View::Waiting {direction=0;}
            }
        }
        Ok(Outcome::Disconnect)
    })();
    let score=last.map_or(0,|g|g.score(side));
    if let Some(rec)=rec {
        let outcome=match &result {Ok(o)=>*o,Err(_)=>Outcome::OutputError};
        let _=rec.save(score,0,opened.elapsed().as_secs(),outcome);
    }
    result?;
    writeln!(out,"ACCESS DENIED — SESSION CLOSED | Score {score}")?;
    out.flush()
}

fn bot_direction(g:Game,side:Side,p:&mut crate::benchmark::Pilot)->i8{
    // Bounded imperfect return policy. Occasional aim offset creates points.
    let target=(g.y+(p.random()%5) as i8-2).clamp(HALF,HEIGHT-1-HALF);
    let delta=target-g.paddles[side.index()];
    if delta.abs()<=1{0}else{delta.signum() as i8}
}
pub fn benchmark(path:&Path,pilot:&mut crate::benchmark::Pilot,out:&mut crate::benchmark::Output)->io::Result<()> {
    let (_tx,rx)=std::sync::mpsc::channel();run_controlled(out,rx,path,None,true,Some(pilot))
}
pub fn launch()->io::Result<()> {
    let path=std::env::var_os("TARPIT_PADDLE_DB").map(PathBuf::from)
        .unwrap_or_else(||PathBuf::from("paddle.sqlite3"));
    let recorder=Recorder::from_session(GameId::PacketPaddle);
    terminal::run_with_io(|out,input,interactive|run(out,input,&path,recorder.as_ref(),interactive))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directional_bytes_and_terminal_arrows() {
        let mut k=Keys::default();
        for key in [b'w',b'K',b'8'] {assert_eq!(k.feed(key),Key::Move(-1));}
        for key in [b's',b'J',b'2'] {assert_eq!(k.feed(key),Key::Move(1));}
        for sequence in [b"\x1b[A",b"\x1bOA"] {
            assert_eq!(k.feed(sequence[0]),Key::Ignore);assert_eq!(k.feed(sequence[1]),Key::Ignore);
            assert_eq!(k.feed(sequence[2]),Key::Move(-1));
        }
        assert_eq!(k.feed(b'\r'),Key::Ignore);assert_eq!(k.feed(b'q'),Key::Quit);
    }
    #[test]
    fn initial_and_final_frames_fit_terminal_writer() {
        let mut out=Vec::new();let mut g=Game::default();
        draw(&mut out,g,Side::Left,None,true).unwrap();
        assert!(out.len()<8192);assert!(String::from_utf8(out).unwrap().contains("PADDLE ROW 8"));
        g.points[1]=TARGET;let mut out=Vec::new();draw(&mut out,g,Side::Right,Some(1),false).unwrap();
        assert!(String::from_utf8(out).unwrap().contains("YOU WIN"));
    }
}
