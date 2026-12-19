//! Brute Force Bricks: single-player original terminal arcade adapter.
mod model;

use model::{Game,Phase,WIDTH,HEIGHT,PADDLE_Y,LEVEL_COUNT};
use crate::{games::GameId,score::{Outcome,Recorder},terminal};
use std::{io::{self,Write},sync::mpsc::{Receiver,RecvTimeoutError},time::{Duration,Instant}};

const SESSION_LIMIT:Duration=Duration::from_secs(30*60);
const INPUT_BUDGET:usize=64;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Key { Move(i8), Launch, Pause, Quit, Ignore }

#[derive(Default)]
struct Keys { escape:u8, parameters:u8 }
impl Keys {
    fn feed(&mut self,byte:u8)->Key {
        // Quit always wins, including an incomplete terminal escape sequence.
        if matches!(byte,b'q'|b'Q'|3) {self.escape=0;return Key::Quit;}
        if byte==27 {self.escape=1;self.parameters=0;return Key::Ignore;}
        if self.escape==1 {
            self.escape=if byte==b'[' {2}else if byte==b'O' {3}else{0};
            if self.escape!=0 {return Key::Ignore;}
        } else if self.escape>=2 {
            // Consume bounded CSI modifiers rather than mistaking their digits
            // for numpad directions. Plain CSI and SS3 arrows work as well.
            if self.escape==2 && (b'0'..=b'?').contains(&byte) {
                self.parameters+=1;if self.parameters>=8 {self.escape=0;}
                return Key::Ignore;
            }
            let ss3=self.escape==3;self.escape=0;
            return match byte {
                b'D'=>Key::Move(-1),b'C'=>Key::Move(1),
                b't' if ss3=>Key::Move(-1),b'v' if ss3=>Key::Move(1),
                _=>Key::Ignore,
            };
        }
        match byte.to_ascii_lowercase() {
            b'a'|b'h'|b'4'=>Key::Move(-1),
            b'd'|b'l'|b'6'=>Key::Move(1),
            b' '=>Key::Launch,b'p'=>Key::Pause,_=>Key::Ignore,
        }
    }
}

#[derive(Default,Debug,PartialEq,Eq)]
struct Actions {direction:i8,launch:bool,pause:bool}
fn collect(input:&Receiver<u8>,keys:&mut Keys,deadline:Instant)->Result<Actions,Outcome> {
    let mut action=Actions::default();
    for _ in 0..INPUT_BUDGET {
        let now=Instant::now();if now>=deadline {return Ok(action);}
        match input.recv_timeout(deadline.saturating_duration_since(now)) {
            Ok(byte)=>match keys.feed(byte) {
                Key::Move(d)=>action.direction=d,
                Key::Launch=>action.launch=true,
                Key::Pause=>action.pause=!action.pause,
                Key::Quit=>return Err(Outcome::Quit),
                Key::Ignore=>{},
            },
            Err(RecvTimeoutError::Timeout)=>return Ok(action),
            Err(RecvTimeoutError::Disconnected)=>return Err(Outcome::Disconnect),
        }
    }
    // No input flood can cause more than one movement per simulation frame.
    std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
    Ok(action)
}

fn draw(out:&mut impl Write,g:&Game,interactive:bool)->io::Result<()> {
    if interactive {write!(out,"\x1b[2J\x1b[H")?;}
    writeln!(out,"BRUTE FORCE BRICKS")?;
    writeln!(out,"STAGE {}/{} {} | LIVES {} | SCORE {} | BRICKS {}",g.level,LEVEL_COUNT,g.title(),g.lives,g.score,g.remaining)?;
    let status=match g.phase {
        Phase::Serve=>"READY: SPACE TO SERVE",
        Phase::Playing if g.paused=>"PAUSED: P TO RESUME",
        Phase::Playing=>"BALL ACTIVE",
        Phase::Won=>"CAMPAIGN CLEARED",
        Phase::Lost=>"NO LIVES LEFT",
    };
    writeln!(out,"{status} | PADDLE COL {}",g.paddle+1)?;
    writeln!(out,"WIDE {} | SLOW {} | PIERCE {}",g.wide,g.slow,g.pierce)?;
    writeln!(out,"+{}+","-".repeat(WIDTH as usize))?;
    for y in 0..HEIGHT {
        write!(out,"|")?;
        for x in 0..WIDTH {
            let cell=if (x,y)==(g.ball_x,g.ball_y) && matches!(g.phase,Phase::Serve|Phase::Playing) {'o'}
                else if y==PADDLE_Y && (x-g.paddle).abs()<=g.half() {'='}
                else if let Some(c)=g.drop_glyph(x,y) {c}
                else {g.brick_glyph(x,y)};
            write!(out,"{cell}")?;
        }
        writeln!(out,"|")?;
    }
    writeln!(out,"+{}+","-".repeat(WIDTH as usize))?;
    writeln!(out,"A/D H/L 4/6 LEFT/RIGHT | SPACE SERVE | P PAUSE | Q QUIT")?;
    writeln!(out,"# NORMAL 2/3 ARMOR W WIDE S SLOW + LIFE P PIERCE")?;
    out.flush()
}

fn run(out:&mut impl Write,input:Receiver<u8>,rec:Option<&Recorder>,interactive:bool)->io::Result<()> {
    let start=Instant::now();let mut game=Game::default();
    let result:io::Result<Outcome>=(|| {
        draw(out,&game,interactive)?;
        let mut keys=Keys::default();
        while start.elapsed()<SESSION_LIMIT {
            let step=Duration::from_millis(game.frame_ms());
            let until=(Instant::now()+step).min(start+SESSION_LIMIT);
            let action=match collect(&input,&mut keys,until) {
                Ok(a)=>a,Err(o)=>return Ok(o),
            };
            if start.elapsed()>=SESSION_LIMIT {return Ok(Outcome::Disconnect);}
            let previous=game;
            if action.pause {game.toggle_pause();}
            game.move_paddle(action.direction);
            if action.launch {game.launch();}
            game.tick();
            if game!=previous {draw(out,&game,interactive)?;}
            match game.phase {
                Phase::Won=>return Ok(Outcome::Cleared),
                Phase::Lost=>return Ok(Outcome::Dead),
                _=>{},
            }
        }
        Ok(Outcome::Disconnect)
    })();
    if let Some(rec)=rec {
        let outcome=match &result {Ok(o)=>*o,Err(_)=>Outcome::OutputError};
        let _=rec.save(game.score,u16::from(game.level),start.elapsed().as_secs(),outcome);
    }
    result?;
    writeln!(out,"ACCESS DENIED — SESSION CLOSED | Score {}",game.score)?;
    out.flush()
}

pub fn launch()->io::Result<()> {
    let recorder=Recorder::from_session(GameId::BruteForceBricks);
    terminal::run_with_io(|out,input,interactive|run(out,input,recorder.as_ref(),interactive))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_accept_directions_space_pause_and_quit_without_return() {
        let mut k=Keys::default();
        for byte in [b'a',b'H',b'4'] {assert_eq!(k.feed(byte),Key::Move(-1));}
        for byte in [b'd',b'L',b'6'] {assert_eq!(k.feed(byte),Key::Move(1));}
        for seq in [b"\x1b[D".as_slice(),b"\x1bOD",b"\x1bOt",b"\x1b[1;5D"] {
            for &byte in &seq[..seq.len()-1] {assert_eq!(k.feed(byte),Key::Ignore);}
            assert_eq!(k.feed(seq[seq.len()-1]),Key::Move(-1));
        }
        for seq in [b"\x1b[C".as_slice(),b"\x1bOC",b"\x1bOv"] {
            for &byte in &seq[..seq.len()-1] {assert_eq!(k.feed(byte),Key::Ignore);}
            assert_eq!(k.feed(seq[seq.len()-1]),Key::Move(1));
        }
        assert_eq!(k.feed(b' '),Key::Launch);assert_eq!(k.feed(b'p'),Key::Pause);
        assert_eq!(k.feed(b'\r'),Key::Ignore);assert_eq!(k.feed(3),Key::Quit);
    }
    #[test]
    fn draw_fits_terminal_and_frame_budget() {
        let mut buf=Vec::new();draw(&mut buf,&Game::default(),true).unwrap();
        assert!(buf.len()<8192);
        let rendered=String::from_utf8(buf).unwrap();
        assert!(rendered.contains("PADDLE COL 21"));
        assert!(rendered.contains("READY: SPACE TO SERVE"));
        assert!(rendered.lines().count()<=24);
        assert!(rendered.lines().all(|line|line.len()<80));
    }
    #[test]
    fn input_budget_keeps_moves_bounded_and_quit_immediate() {
        let (tx,rx)=std::sync::mpsc::channel();let mut keys=Keys::default();
        for _ in 0..100 {tx.send(b'd').unwrap();}
        let a=collect(&rx,&mut keys,Instant::now()+Duration::from_millis(20)).ok().unwrap();
        assert_eq!(a,Actions{direction:1,launch:false,pause:false});
        let remaining=rx.try_iter().count();assert!(remaining>=100-INPUT_BUDGET);
        tx.send(b'q').unwrap();
        assert!(matches!(collect(&rx,&mut keys,Instant::now()+Duration::from_secs(1)),Err(Outcome::Quit)));
    }
}
