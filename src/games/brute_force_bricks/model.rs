//! Original deterministic brick-clearing campaign. No external assets or RNG.
//! Horizontal sub-cell rates and vertical cell steps are resolved axis by axis
//! so a ball cannot skip a thin brick even at the fastest level.

pub const WIDTH: i16 = 41;
pub const HEIGHT: i16 = 16;
pub const PADDLE_Y: i16 = HEIGHT - 2;
const NORMAL_HALF: i16 = 3;
const WIDE_HALF: i16 = 5;
pub const MAX_LIVES: u8 = 5;
const COLS: usize = 8;
const ROWS: usize = 4;
const BRICK_WIDTH: i16 = 4;
const STRIDE: i16 = 5;
const DROP_SLOTS: usize = 8;
const POWER_TICKS: u16 = 100;

// Each band is an independent, original eight-slot layout. Four rows fit a
// conventional 80x24 SSH terminal with the HUD, paddle and controls.
const LEVELS: [[[u8; COLS]; ROWS]; 6] = [
    [*b"..####..", *b".##W###.", *b"##....##", *b"..S+##.."],
    [*b"##.22.##", *b".#S##W#.", *b"##.22.##", *b"...++..."],
    [*b"2#P##W#2", *b".##22##.", *b"##....##", *b".S#22#+."],
    [*b"222..222", *b"2P####W2", *b".##33##.", *b"+S#..##+"],
    [*b"33#22#33", *b"2W2..2P2", *b"##2222##", *b".S+###+."],
    [*b"33322333", *b"3P2##2W3", *b"22S22+22", *b".3##W#3."],
];
pub const LEVEL_COUNT: u8 = LEVELS.len() as u8;
const TITLES: [&str; LEVELS.len()] = [
    "Handshake", "Checksum", "Relay", "Circuit", "Fortress", "Final Lock",
];
const BASE_MS: [u64; LEVELS.len()] = [110, 100, 90, 80, 70, 60];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power { Wide, Slow, Life, Pierce }
impl Power {
    pub fn glyph(self) -> char {
        match self { Self::Wide=>'W', Self::Slow=>'S', Self::Life=>'+', Self::Pierce=>'P' }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Brick { Empty, Solid(u8), Bonus(Power) }
impl Brick {
    fn from_char(c: u8) -> Self {
        match c {
            b'#'=>Self::Solid(1), b'2'=>Self::Solid(2), b'3'=>Self::Solid(3),
            b'W'=>Self::Bonus(Power::Wide), b'S'=>Self::Bonus(Power::Slow),
            b'+'=>Self::Bonus(Power::Life), b'P'=>Self::Bonus(Power::Pierce),
            _=>Self::Empty,
        }
    }
    fn glyph(self) -> char {
        match self {
            Self::Empty=>' ', Self::Solid(1)=>'#', Self::Solid(hp)=>char::from(b'0'+hp),
            Self::Bonus(power)=>power.glyph(),
        }
    }
    #[cfg(test)]
    fn hp(self)->u8 { match self {Self::Empty=>0,Self::Solid(hp)=>hp,Self::Bonus(_)=>1} }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Drop { x: i16, y: i16, power: Power }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Serve, Playing, Won, Lost }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Game {
    bricks: [Brick; COLS*ROWS],
    drops: [Option<Drop>; DROP_SLOTS],
    pub level: u8,
    pub lives: u8,
    pub score: u64,
    pub remaining: u8,
    pub paddle: i16,
    pub ball_x: i16,
    pub ball_y: i16,
    dx: i16,
    dy: i16,
    // Three thirds of a horizontal cell per frame at the edge, one third
    // near the center. A zero horizontal velocity is never possible.
    rate: u8,
    carry: u8,
    pub phase: Phase,
    pub paused: bool,
    pub wide: u16,
    pub slow: u16,
    pub pierce: u16,
    drop_step: bool,
}
impl Default for Game {
    fn default() -> Self {
        let mut g=Self {
            bricks:[Brick::Empty;COLS*ROWS],drops:[None;DROP_SLOTS],
            level:1,lives:3,score:0,remaining:0,paddle:WIDTH/2,
            ball_x:WIDTH/2,ball_y:PADDLE_Y-1,dx:1,dy:-1,rate:2,carry:0,
            phase:Phase::Serve,paused:false,wide:0,slow:0,pierce:0,drop_step:false,
        };
        g.load_level();
        g
    }
}
impl Game {
    fn load_level(&mut self) {
        self.remaining=0;
        for (row,band) in LEVELS[(self.level-1) as usize].iter().enumerate() {
            for (col,&c) in band.iter().enumerate() {
                let brick=Brick::from_char(c);
                self.bricks[row*COLS+col]=brick;
                if brick!=Brick::Empty { self.remaining+=1; }
            }
        }
        self.reset_serve();
    }
    fn reset_serve(&mut self) {
        self.wide=0;self.slow=0;self.pierce=0;
        self.drops=[None;DROP_SLOTS];self.drop_step=false;self.paused=false;
        self.paddle=WIDTH/2;self.ball_x=self.paddle;self.ball_y=PADDLE_Y-1;
        self.dx=if (self.level+self.lives)%2==0 {1}else{-1};
        self.dy=-1;self.rate=2;self.carry=0;self.phase=Phase::Serve;
    }
    pub fn title(&self)->&'static str { TITLES[(self.level-1) as usize] }
    pub fn half(&self)->i16 { if self.wide>0 {WIDE_HALF}else{NORMAL_HALF} }
    pub fn frame_ms(&self)->u64 {
        let base=BASE_MS[(self.level-1) as usize];
        if self.slow>0 {base+base/2}else{base}
    }
    fn clamp_paddle(&mut self) { let h=self.half();self.paddle=self.paddle.clamp(h,WIDTH-1-h); }
    pub fn move_paddle(&mut self,direction:i8) {
        if self.paused || !matches!(self.phase,Phase::Serve|Phase::Playing) {return;}
        self.paddle+=i16::from(direction.signum())*2;self.clamp_paddle();
        if self.phase==Phase::Serve {self.ball_x=self.paddle;}
    }
    pub fn launch(&mut self) { if self.phase==Phase::Serve {self.phase=Phase::Playing;} }
    pub fn toggle_pause(&mut self) {
        if self.phase==Phase::Playing {self.paused=!self.paused;}
    }
    // Bricks occupy four cells separated by a one-cell gap; the outer
    // columns are also empty. Reject coordinates before indexing.
    fn brick_at(x:i16,y:i16)->Option<usize> {
        if x<1 || x>=WIDTH-1 || y<1 || y>ROWS as i16 {return None;}
        let col=(x-1)/STRIDE;
        if (x-1)%STRIDE>=BRICK_WIDTH || col>=COLS as i16 {return None;}
        Some((y as usize-1)*COLS+col as usize)
    }
    pub fn brick_glyph(&self,x:i16,y:i16)->char {
        Self::brick_at(x,y).map_or(' ',|i|self.bricks[i].glyph())
    }
    pub fn drop_glyph(&self,x:i16,y:i16)->Option<char> {
        self.drops.iter().flatten().find(|d|d.x==x && d.y==y).map(|d|d.power.glyph())
    }
    fn spawn_drop(&mut self, i:usize,power:Power) {
        if let Some(slot)=self.drops.iter_mut().find(|slot|slot.is_none()) {
            *slot=Some(Drop{x:1+(i%COLS) as i16*STRIDE+BRICK_WIDTH/2,
                            y:2+(i/COLS) as i16,power});
        }
    }
    // Returns true only for a blocking brick. A pierced brick is destroyed
    // and the ball continues through the now-empty cell.
    fn hit(&mut self,x:i16,y:i16)->bool {
        let Some(i)=Self::brick_at(x,y) else{return false};
        let brick=self.bricks[i];if brick==Brick::Empty {return false;}
        self.score=self.score.saturating_add(10);
        if let Brick::Solid(hp)=brick {
            if hp>1 && self.pierce==0 {
                self.bricks[i]=Brick::Solid(hp-1);
                return true;
            }
        }
        self.bricks[i]=Brick::Empty;self.remaining-=1;
        self.score=self.score.saturating_add(40);
        if let Brick::Bonus(power)=brick {self.spawn_drop(i,power);}
        self.pierce==0
    }
    fn catch(&mut self,power:Power) {
        self.score=self.score.saturating_add(100);
        match power {
            Power::Wide=>self.wide=POWER_TICKS,
            Power::Slow=>self.slow=POWER_TICKS,
            Power::Life=>self.lives=(self.lives+1).min(MAX_LIVES),
            Power::Pierce=>self.pierce=POWER_TICKS,
        }
        self.clamp_paddle();
    }
    fn covered(&self,x:i16)->bool { (x-self.paddle).abs()<=self.half() }
    fn move_drops(&mut self) {
        self.drop_step=!self.drop_step;
        if !self.drop_step {return;}
        for i in 0..DROP_SLOTS {
            let Some(mut d)=self.drops[i] else{continue};
            d.y+=1;
            if d.y>=PADDLE_Y {
                self.drops[i]=None;
                if d.y==PADDLE_Y && self.covered(d.x) {self.catch(d.power);}
            } else {self.drops[i]=Some(d);}
        }
    }
    fn rebound(&mut self) {
        let offset=self.ball_x-self.paddle;
        if offset!=0 {self.dx=offset.signum();}
        let distance=offset.abs();
        self.rate=if distance<=1 {1}
                  else if distance<self.half() {2}
                  else {3};
        // Preserve the horizontal carry to keep angles deterministic and
        // avoid a fixed repeating reset at every paddle rebound.
        self.dy=-1;
    }
    fn miss(&mut self) {
        self.lives-=1;
        if self.lives==0 {
            self.phase=Phase::Lost;self.drops=[None;DROP_SLOTS];
            self.wide=0;self.slow=0;self.pierce=0;self.clamp_paddle();
        } else {self.reset_serve();}
    }
    fn complete_level(&mut self) {
        self.score=self.score.saturating_add(250*u64::from(self.level));
        if self.level==LEVEL_COUNT {
            self.score=self.score.saturating_add(1000);
            self.phase=Phase::Won;self.drops=[None;DROP_SLOTS];
            self.wide=0;self.slow=0;self.pierce=0;self.clamp_paddle();
        } else {self.level+=1;self.load_level();}
    }
    pub fn tick(&mut self) {
        if self.phase!=Phase::Playing || self.paused {return;}
        // Expire active effects on simulation ticks, not while serving or
        // paused. The real-time adapter still enforces its session deadline.
        self.wide=self.wide.saturating_sub(1);
        self.slow=self.slow.saturating_sub(1);
        self.pierce=self.pierce.saturating_sub(1);
        self.clamp_paddle();
        self.carry+=self.rate;
        if self.carry>=3 {
            self.carry-=3;
            if !(0..WIDTH).contains(&(self.ball_x+self.dx)) {self.dx=-self.dx;}
            let nx=self.ball_x+self.dx;
            if self.hit(nx,self.ball_y) {self.dx=-self.dx;} else {self.ball_x=nx;}
        }
        // Handle a last horizontal hit before testing a vertical collision.
        if self.remaining==0 {self.complete_level();return;}
        if self.ball_y==0 && self.dy<0 {self.dy=1;}
        let ny=self.ball_y+self.dy;
        if self.dy>0 && ny==PADDLE_Y && self.covered(self.ball_x) {
            self.rebound();
        } else if ny>=HEIGHT {
            self.miss();return;
        } else if self.hit(self.ball_x,ny) {
            self.dy=-self.dy;
        } else {
            self.ball_y=ny;
        }
        if self.remaining==0 {self.complete_level();return;}
        self.move_drops();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_original_layouts_are_valid_and_progressively_tougher() {
        let mut g=Game::default();let mut previous=0;let mut previous_ms=u64::MAX;
        let mut unique=std::collections::HashSet::new();
        for (i,level) in LEVELS.iter().enumerate() {
            assert!(level.iter().flatten().all(|&c|b".#23WS+P".contains(&c)));
            assert!(unique.insert(*level));
            g.level=i as u8+1;g.load_level();
            assert!(g.remaining>0);
            let hp:u32=g.bricks.iter().map(|b|u32::from(b.hp())).sum();
            assert!(hp>previous,"level {} HP {} <= {}",i+1,hp,previous);
            previous=hp;
            assert!(g.frame_ms()<previous_ms);previous_ms=g.frame_ms();
        }
    }
    #[test]
    fn serve_moves_with_paddle_and_pause_freezes_all_physics() {
        let mut g=Game::default();let before=g;g.tick();assert_eq!(g,before);
        for _ in 0..50 {g.move_paddle(-1);}assert_eq!(g.paddle,NORMAL_HALF);
        assert_eq!(g.paddle,g.ball_x);g.launch();g.tick();assert_eq!(g.ball_y,PADDLE_Y-2);
        g.toggle_pause();let paused=g;g.tick();g.move_paddle(1);assert_eq!(g,paused);
        g.toggle_pause();g.tick();assert_ne!(g.ball_y,paused.ball_y);
    }
    #[test]
    fn walls_and_paddle_edges_change_direction_without_skipping_cells() {
        let mut g=Game::default();g.launch();g.ball_x=0;g.ball_y=0;g.dx=-1;g.dy=-1;g.rate=3;
        g.tick();assert_eq!((g.ball_x,g.ball_y,g.dx,g.dy),(1,1,1,1));
        // At the bottom edge, steer a grazing hit towards that edge.
        g.ball_x=g.paddle-g.half();g.ball_y=PADDLE_Y-1;g.dy=1;g.rate=1;g.carry=0;
        g.tick();assert_eq!((g.dx,g.dy,g.rate),(-1,-1,3));
        assert_eq!(g.ball_y,PADDLE_Y-1);
    }
    #[test]
    fn armored_bricks_take_multiple_hits_and_gap_is_empty() {
        let mut g=Game::default();g.level=3;g.load_level();
        assert_eq!(g.brick_glyph(1,1),'2');let count=g.remaining;
        g.launch();g.ball_x=1;g.ball_y=0;g.dy=1;g.rate=1;g.carry=0;
        g.tick();assert_eq!(g.brick_glyph(1,1),'#');assert_eq!(g.remaining,count);assert_eq!(g.score,10);
        g.dy=1;g.rate=1;g.carry=0;g.tick();
        assert_eq!(g.remaining,count-1);assert_eq!(g.score,60);
        assert_eq!(g.brick_glyph(5,1),' ');assert!(Game::brick_at(5,1).is_none());
    }
    #[test]
    fn powers_fall_catch_expire_and_miss_without_unbounded_state() {
        let mut g=Game::default();g.launch();
        let i=COLS+3;assert_eq!(g.bricks[i],Brick::Bonus(Power::Wide));
        let count=g.remaining;assert!(g.hit(1+3*STRIDE,2));
        assert_eq!(g.remaining,count-1);assert_eq!(g.drops.iter().flatten().count(),1);
        let x=g.drops.iter().flatten().next().unwrap().x;
        g.paddle=x;
        for _ in 0..ROWS+HEIGHT as usize*2 {g.move_drops();}
        assert_eq!(g.wide,POWER_TICKS);assert_eq!(g.half(),WIDE_HALF);
        g.catch(Power::Slow);assert_eq!(g.frame_ms(),165);
        for _ in 0..10 {g.catch(Power::Life);}assert_eq!(g.lives,MAX_LIVES);
        g.pierce=POWER_TICKS;g.bricks[0]=Brick::Solid(3);g.remaining+=1;
        assert!(!g.hit(1,1));assert_eq!(g.brick_glyph(1,1),' ');
        g.wide=1;g.slow=1;g.pierce=1;g.paddle=WIDE_HALF;g.ball_y=10;
        g.tick();assert_eq!((g.wide,g.slow,g.pierce),(0,0,0));assert_eq!(g.frame_ms(),110);
        // A missed drop is discarded instead of granting its effect.
        g.drops[0]=Some(Drop{x:WIDTH-1,y:PADDLE_Y-1,power:Power::Wide});
        g.paddle=NORMAL_HALF;g.drop_step=false;g.move_drops();assert_eq!(g.wide,0);
        assert!(g.drops[0].is_none());
    }
    #[test]
    fn last_brick_advances_and_final_level_ends_in_win() {
        let mut g=Game::default();
        for level in 1..=LEVEL_COUNT {
            assert_eq!(g.level,level);
            g.bricks=[Brick::Empty;COLS*ROWS];g.bricks[0]=Brick::Solid(1);g.remaining=1;
            g.launch();g.ball_x=1;g.ball_y=0;g.dy=1;g.rate=1;g.carry=0;
            g.tick();
            assert_eq!(g.phase,if level==LEVEL_COUNT {Phase::Won}else{Phase::Serve});
        }
        assert_eq!(g.score,6*50+250*21+1000);let end=g;g.tick();g.move_paddle(1);assert_eq!(g,end);
    }
    #[test]
    fn missed_balls_consume_lives_then_close_campaign() {
        let mut g=Game::default();let bricks=g.bricks;
        for lives in (0..3).rev() {
            g.launch();g.ball_y=HEIGHT-1;g.ball_x=0;g.dy=1;g.wide=20;
            g.tick();assert_eq!(g.lives,lives);assert_eq!(g.bricks,bricks);
            assert_eq!(g.wide,0);
            assert_eq!(g.phase,if lives==0 {Phase::Lost}else{Phase::Serve});
        }
    }
    // The following policy is test-only. It evaluates possible legal paddle
    // moves with copies of the real simulation, never alters the played board,
    // and checks that every original stage is actually reachable and clearable.
    fn towards(g:&Game,target:i16)->i8 {
        if (target-g.paddle).abs()<=1 {0}else{(target-g.paddle).signum() as i8}
    }
    fn choose_aim(g:&Game,random:&mut u32)->i16 {
        let hp=|state:&Game|state.bricks.iter().map(|b|u32::from(b.hp())).sum::<u32>();
        let mut best=None;
        for target in NORMAL_HALF..WIDTH-NORMAL_HALF {
            let mut trial=*g;
            for _ in 0..HEIGHT {
                trial.move_paddle(towards(&trial,target));trial.tick();
                if trial.phase!=Phase::Playing || trial.dy<0 {break;}
            }
            if trial.phase!=Phase::Playing || trial.dy>=0 {continue;}
            // Simulate the next flight up to its next downward rebound.
            for _ in 0..HEIGHT*2 {
                trial.tick();
                if trial.level!=g.level || trial.phase!=Phase::Playing || trial.dy>0 {break;}
            }
            let hits=if trial.level!=g.level || trial.phase==Phase::Won {100}
                     else {hp(g).saturating_sub(hp(&trial))};
            *random=random.wrapping_mul(1664525).wrapping_add(1013904223);
            // Prefer a route that actually hits a brick; vary equal choices.
            let rank=(hits,*random);
            if best.is_none_or(|(old,_)|rank>old) {best=Some((rank,target));}
        }
        best.map_or(g.ball_x,|(_,target)|target)
    }
    #[test]
    fn complete_campaign_with_legal_paddle_actions() {
        let mut g=Game::default();let mut random=17;let mut aim=None;
        let mut time_ms=0;
        for _ in 0..30_000 {
            if g.phase==Phase::Serve {aim=None;g.launch();}
            if g.dy<0 || g.ball_y<=ROWS as i16+1 {aim=None;}
            let target=if g.dy>0 && g.ball_y>ROWS as i16+1 {
                *aim.get_or_insert_with(||choose_aim(&g,&mut random))
            } else {g.ball_x};
            g.move_paddle(towards(&g,target));time_ms+=g.frame_ms();g.tick();
            if matches!(g.phase,Phase::Won|Phase::Lost) {break;}
        }
        assert_eq!(g.phase,Phase::Won,"ended at stage {}, {} bricks, {} lives, {} ms",g.level,g.remaining,g.lives,time_ms);
        assert!(time_ms<30*60*1000,"campaign exceeded the session limit: {} ms",time_ms);
        assert!(g.score>10_000);
        println!("full legal campaign cleared in {} simulated seconds, score {}",time_ms/1000,g.score);
    }
    #[test]
    fn bounded_trajectory_under_many_legal_inputs() {
        for seed in 0..24u32 {
            let mut random=seed+1;let mut g=Game::default();
            for _ in 0..4000 {
                random=random.wrapping_mul(1664525).wrapping_add(1013904223);
                g.move_paddle(((random>>16)%3) as i8-1);g.launch();g.tick();
                assert!((0..WIDTH).contains(&g.ball_x));
                assert!((0..HEIGHT).contains(&g.ball_y));
                assert!((g.half()..WIDTH-g.half()).contains(&g.paddle));
                assert_eq!(g.remaining as usize,g.bricks.iter().filter(|&&b|b!=Brick::Empty).count());
                assert!(g.rate>=1 && g.rate<=3 && g.carry<3);
                assert!(g.dx.abs()==1 && g.dy.abs()==1);
                if matches!(g.phase,Phase::Won|Phase::Lost) {break;}
            }
        }
    }
}
