//! The Depths: persistent multiplayer roguelike preview.
mod map;
mod model;
mod store;
use self::{map::*,model::*,store::Store};
use crate::{games::GameId,score::{Outcome,Recorder}};
use std::{io::{self,Write},path::PathBuf,sync::mpsc::{Receiver,RecvTimeoutError},thread,
    time::{Duration,Instant,SystemTime,UNIX_EPOCH}};
const POLL:Duration=Duration::from_millis(500);
const PACE:Duration=Duration::from_millis(100);
const SAVE:Duration=Duration::from_secs(30);
fn now()->i64{SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs().min(i64::MAX as u64) as i64}
fn storage(_:rusqlite::Error)->io::Error{io::Error::other("shared dungeon storage unavailable")}
fn key_action(key:u8)->Option<Action>{
    Some(match key.to_ascii_lowercase(){
        b'w'|b'k'=>Action::Move(Dir::Up),b'a'|b'h'=>Action::Move(Dir::Left),
        b's'|b'j'=>Action::Move(Dir::Down),b'd'|b'l'=>Action::Move(Dir::Right),
        b'.'=>Action::Wait,b'g'=>Action::Pick,b'e'=>Action::Eat,b'f'=>Action::Feed,b'>'=>Action::Exit,
        _=>return None
    })
}
fn zone(p:Pos)->&'static str{
    if safe(p){"entry"}else if p%WIDTH<GATE_X{"western galleries"}else if p%WIDTH>GATE_X{"eastern galleries"}else{"gate"}
}
fn draw(out:&mut impl Write,w:&World,p:Player,message:&str,who:bool,interactive:bool)->io::Result<()>{
    if interactive{write!(out,"\x1b[2J\x1b[H")?;}
    writeln!(out,"THE DEPTHS | SHARED DUNGEON")?;
    writeln!(out,"PLAYER P{} | PLAYERS {}/{} | REVISION {} | TURNS {}",p.id,w.players.len(),MAX_PLAYERS,w.revision,p.turns)?;
    writeln!(out,"HP {}/{} | HUNGER {}/{} | FOOD {} | KEY {} | BLADE {} | SCORE {}",
        p.hp,HP,p.hunger,HUNGER,p.food,if p.key{"Y"}else{"N"},if p.blade{"Y"}else{"N"},p.score)?;
    for y in 0..HEIGHT{
        for x in 0..WIDTH{
            let cell=pos(x,y);
            let c=if let Some((i,other))=w.players.iter().enumerate().find(|(_,a)|a.pos==cell){
                if other.id==p.id{'@'}else{(b'A'+i as u8) as char}
            }else if w.pet==cell{'p'}
            else if w.enemies.iter().any(|e|e.pos==cell){'g'}
            else if !w.map.tile(cell){'#'}
            else if cell==w.map.door&&!w.unlocked{'+'}
            else if w.items.iter().any(|a|a.pos==cell&&a.kind==Kind::Key){Kind::Key.glyph()}
            else if w.items.iter().any(|a|a.pos==cell&&a.kind==Kind::Blade){Kind::Blade.glyph()}
            else if w.corpses.iter().any(|c|c.pos==cell){'%'}
            else if w.items.iter().any(|a|a.pos==cell){Kind::Food.glyph()}
            else if cell==w.map.exit{'>'}
            else{'.'};
            write!(out,"{c}")?;
        }
        writeln!(out)?;
    }
    writeln!(out,"@ YOU  A-H ALLY  g FOE  p PET  + LOCK  ? KEY  ! FOOD  ) BLADE  % CORPSE  > EXIT")?;
    write!(out,"Pet: ")?;
    if let Some(id)=w.owner{writeln!(out,"follows P{id}")?;}else{writeln!(out,"unclaimed")?;}
    if who{
        writeln!(out,"WHO | THE DEPTHS")?;
        for (i,a) in w.players.iter().enumerate(){
            writeln!(out,"{} P{} | {} | HP {}/{}",if a.id==p.id{'@'}else{(b'A'+i as u8) as char},a.id,zone(a.pos),a.hp,HP)?;
        }
        writeln!(out,"Corpses in dungeon: {}",w.corpses.len())?;
        for c in &w.corpses{
            writeln!(out,"% P{} | {} | deceased",c.id,zone(c.pos))?;
        }
    }
    writeln!(out,"WASD/HJKL MOVE/ATTACK | . WAIT | G PICK | E EAT | F FEED | > EXIT | ? WHO | Q QUIT")?;
    writeln!(out,"{message}")?;
    out.flush()
}
fn save(rec:Option<&Recorder>,p:Player,start:Instant,outcome:Outcome){
    if let Some(r)=rec{let _=r.save(p.score as u64,1,start.elapsed().as_secs(),outcome);}
}
fn run(out:&mut impl Write,input:Receiver<u8>,store:&mut Store,rec:Option<&Recorder>,interactive:bool)->io::Result<()>{
    let Some(initial)=store.join(now()).map_err(storage)?else{
        writeln!(out,"DUNGEON FULL — ACCESS DENIED")?;return out.flush()
    };
    let mut w=initial.world;let mut p=initial.turn.player;let id=p.id;
    let start=Instant::now();let mut next_poll=start+POLL;let mut next_save=start+SAVE;
    let mut who=false;let mut status=initial.turn.message;
    let result:io::Result<Outcome>=(||{
        draw(out,&w,p,status,who,interactive)?;
        loop{
            if Instant::now()>=next_save{save(rec,p,start,Outcome::Playing);next_save=Instant::now()+SAVE;}
            if Instant::now()>=next_poll{
                let Some(v)=store.action(id,Action::Poll,now()).map_err(storage)?else{
                    writeln!(out,"SESSION EXPIRED")?;return Ok(Outcome::Disconnect)
                };
                let changed=v.world.revision!=w.revision;p=v.turn.player;w=v.world;
                if changed{draw(out,&w,p,status,who,interactive)?;}
                next_poll=Instant::now()+POLL;
            }
            match input.recv_timeout(next_poll.min(next_save).saturating_duration_since(Instant::now())){
                Ok(b'q'|b'Q'|3)=>return Ok(Outcome::Quit),
                Ok(b'?')=>{who=!who;draw(out,&w,p,status,who,interactive)?;thread::sleep(PACE);}
                Ok(k)=>{
                    if let Some(action)=key_action(k){
                        let Some(v)=store.action(id,action,now()).map_err(storage)?else{
                            writeln!(out,"SESSION EXPIRED")?;return Ok(Outcome::Disconnect)
                        };
                        w=v.world;p=v.turn.player;status=v.turn.message;
                        draw(out,&w,p,status,who,interactive)?;
                        match v.turn.end{
                            Some(End::Dead)=>return Ok(Outcome::Dead),
                            Some(End::Escaped)=>return Ok(Outcome::Cleared),
                            None=>{}
                        }
                        next_poll=Instant::now()+POLL;
                    }
                    thread::sleep(PACE);
                }
                Err(RecvTimeoutError::Timeout)=>{},
                Err(RecvTimeoutError::Disconnected)=>return Ok(Outcome::Disconnect),
            }
        }
    })();
    let _=store.leave(id);
    let outcome=match &result{Ok(o)=>*o,Err(_)=>Outcome::OutputError};
    save(rec,p,start,outcome);result?;
    let ending=match outcome{
        Outcome::Dead=>"YOU DIED — ACCESS DENIED — SESSION CLOSED",
        Outcome::Cleared=>"EXPEDITION COMPLETE — SESSION CLOSED",
        _=>"ACCESS DENIED — SESSION CLOSED",
    };
    writeln!(out,"{ending} | Score {}",p.score)?;out.flush()
}
pub fn launch()->io::Result<()>{
    let path=std::env::var_os("TARPIT_DEPTHS_DB").map(PathBuf::from).unwrap_or_else(||PathBuf::from("depths.sqlite3"));
    let recorder=Recorder::from_session(GameId::TheDepths);
    crate::terminal::run_with_io(|out,input,interactive|{
        let mut s=Store::open(&path).map_err(storage)?;
        run(out,input,&mut s,recorder.as_ref(),interactive)
    })
}
