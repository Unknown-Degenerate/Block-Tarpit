//! Bounded, original arcade physics. Coordinates are in terminal cells;
//! substeps resolve each axis independently to avoid tunnelling through bricks.
pub const WIDTH: i16 = 60;
pub const HEIGHT: i16 = 18;
pub const PADDLE_Y: i16 = HEIGHT-2;
pub const FRAME_MS: u64 = 33;
pub const MAX_LIVES: u8 = 5;
const COLS: usize = 12;
const ROWS: usize = 6;
const MAX_BALLS: usize = 6;
const MAX_DROPS: usize = 12;
const LEVELS: [[&[u8;12];6];6] = [
    [b"....####....",b"..########..",b".##......##.",b"##..####..##",b".##......##.",b"...######..."],
    [b"222......222",b".##222222##.",b"##..####..##",b".##..##..##.",b"..##....##..",b"....####...."],
    [b"22##....##22",b"##22####22##",b"##..2222..##",b".##X....X##.",b"..########..",b"...##..##..."],
    [b"222222222222",b"##..3333..##",b"2##X....X##2",b".###2222###.",b"..##....##..",b"....####...."],
    [b"333222222333",b"22##2222##22",b"##X##..##X##",b".22######22.",b"..33333333..",b"....####...."],
    [b"333333333333",b"22#222222#22",b"3X##....##X3",b"2233####3322",b".2222222222.",b"..##.##.##.."],
];
const TITLES: [&str;6]=["Handshake","Checksum","Relay","Circuit","Fortress","Final Lock"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Power { Wide, Slow, Life, Multi }
impl Power {pub fn glyph(self)->char {match self {Self::Wide=>'W',Self::Slow=>'S',Self::Life=>'+',Self::Multi=>'M'}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Brick { Empty, Solid(u8), Steel }
impl Brick {fn glyph(self)->char {match self {Self::Empty=>' ',Self::Solid(1)=>'#',Self::Solid(n)=>char::from(b'0'+n),Self::Steel=>'X'}}}
#[derive(Clone,Copy,Debug,PartialEq)]
struct Ball {x:f32,y:f32,vx:f32,vy:f32}
#[derive(Clone,Copy,Debug,PartialEq)]
struct Drop {x:i16,y:f32,power:Power}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase { Serve, Playing, Lost }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Game {
    bricks:[Brick;COLS*ROWS],
    balls:[Option<Ball>;MAX_BALLS],
    drops:[Option<Drop>;MAX_DROPS],
    pub level:u16,pub lives:u8,pub score:u64,pub remaining:u8,
    pub paddle:f32,pub phase:Phase,pub paused:bool,pub glide:bool,
    pub wide:u16,pub slow:u16,pub combo:u8,
    direction:i8, hold:u8, rng:u32,
}
impl Default for Game {fn default()->Self {Self::new(17)}}
impl Game {
    pub fn new(seed:u32)->Self {
        let mut g=Self{bricks:[Brick::Empty;COLS*ROWS],balls:[None;MAX_BALLS],
            drops:[None;MAX_DROPS],level:1,lives:3,score:0,remaining:0,paddle:30.,
            phase:Phase::Serve,paused:false,glide:false,wide:0,slow:0,combo:0,
            direction:0,hold:0,rng:seed.max(1)};
        g.load_level();g
    }
    fn random(&mut self)->u32 {self.rng^=self.rng<<13;self.rng^=self.rng>>17;self.rng^=self.rng<<5;self.rng}
    fn load_level(&mut self) {
        let idx=(usize::from(self.level)-1)%LEVELS.len();
        let cycle=(self.level-1)/6;
        self.remaining=0;
        for row in 0..ROWS {for col in 0..COLS {
            let src=if cycle%2==1 {COLS-1-col}else{col};
            let c=LEVELS[idx][row][src];
            let b=match c {b'X'=>Brick::Steel,b'.'=>Brick::Empty,
                _=>Brick::Solid((if c==b'#' {1}else{c-b'0'}+cycle.min(2) as u8).min(3))};
            self.bricks[row*COLS+col]=b;
            if matches!(b,Brick::Solid(_)){self.remaining+=1;}
        }}
        self.reset_serve();
    }
    fn reset_serve(&mut self) {
        self.wide=0;self.slow=0;self.combo=0;self.drops=[None;MAX_DROPS];
        self.balls=[None;MAX_BALLS];self.paddle=30.;self.paused=false;
        self.direction=0;self.hold=0;self.phase=Phase::Serve;
        self.balls[0]=Some(Ball{x:self.paddle,y:(PADDLE_Y-1) as f32,
            vx:if (self.level%2+u16::from(self.lives))%2==0 {0.70}else{-0.70},vy:-0.48});
    }
    pub fn title(&self)->&'static str {TITLES[(usize::from(self.level)-1)%6]}
    pub fn half(&self)->i16 {if self.wide>0 {8}else{5}}
    pub fn paddle_col(&self)->i16 {self.paddle.round() as i16}
    pub fn ball_count(&self)->usize {self.balls.iter().flatten().count()}
    pub fn ball_at(&self,x:i16,y:i16)->bool {self.balls.iter().flatten().any(|b|b.x.round() as i16==x&&b.y.round() as i16==y)}
    pub fn covered(&self,x:i16)->bool {x>=self.paddle_col()-self.half() && x<self.paddle_col()+self.half()}
    fn clamp_paddle(&mut self) {let h=self.half() as f32;self.paddle=self.paddle.clamp(h,WIDTH as f32-h);}
    pub fn move_paddle(&mut self,d:i8) {if !self.paused && self.phase!=Phase::Lost {self.direction=d.signum();self.hold=4;}}
    pub fn stop(&mut self){self.direction=0;self.hold=0;}
    pub fn toggle_glide(&mut self){self.glide=!self.glide;self.stop();}
    pub fn launch(&mut self){if self.phase==Phase::Serve {self.phase=Phase::Playing;}}
    pub fn toggle_pause(&mut self){if self.phase==Phase::Playing {self.paused=!self.paused;self.stop();}}
    fn brick_at(x:i16,y:i16)->Option<usize>{
        if !(0..WIDTH).contains(&x)|| !(2..2+ROWS as i16).contains(&y){return None;}
        Some((y as usize-2)*COLS+x as usize/5)
    }
    pub fn brick_glyph(&self,x:i16,y:i16)->char {Self::brick_at(x,y).map_or(' ',|i|self.bricks[i].glyph())}
    pub fn drop_glyph(&self,x:i16,y:i16)->Option<char>{self.drops.iter().flatten().find(|d|d.x==x&&d.y.round() as i16==y).map(|d|d.power.glyph())}
    fn hit(&mut self,x:f32,y:f32)->bool {
        let Some(i)=Self::brick_at(x.round() as i16,y.round() as i16) else{return false};
        let Brick::Solid(hp)=self.bricks[i] else{return self.bricks[i]==Brick::Steel;};
        self.combo=(self.combo+1).min(10);
        self.score=self.score.saturating_add(10+u64::from(self.combo)*2);
        if hp>1 {self.bricks[i]=Brick::Solid(hp-1);return true;}
        self.bricks[i]=Brick::Empty;self.remaining-=1;
        self.score=self.score.saturating_add(40);
        if self.random()%100<14 {
            let power=match self.random()%4 {0=>Power::Wide,1=>Power::Slow,2=>Power::Life,_=>Power::Multi};
            if let Some(slot)=self.drops.iter_mut().find(|s|s.is_none()){
                *slot=Some(Drop{x:(i%COLS) as i16*5+2,y:(2+i/COLS) as f32,power});
            }
        }
        true
    }
    fn catch(&mut self,p:Power){
        self.score=self.score.saturating_add(100);
        match p {
            Power::Wide=>self.wide=450,Power::Slow=>self.slow=300,
            Power::Life=>self.lives=(self.lives+1).min(MAX_LIVES),
            Power::Multi=>{
                // Split one existing ball into three (bounded to six total).
                if let Some(b)=self.balls.iter().flatten().next().copied(){
                    for vx in [-0.85,0.85]{
                        if let Some(slot)=self.balls.iter_mut().find(|s|s.is_none()){
                            *slot=Some(Ball{vx,vy:if b.vy<0. {-b.vy.abs()}else{b.vy.abs()},..b});
                        }
                    }
                }
            }
        }
        self.clamp_paddle();
    }
    fn move_drops(&mut self) {
        for i in 0..MAX_DROPS {
            let Some(mut d)=self.drops[i] else{continue};d.y+=0.20;
            if d.y>=PADDLE_Y as f32 {
                self.drops[i]=None;if self.covered(d.x){self.catch(d.power);}
            }else{self.drops[i]=Some(d);}
        }
    }
    fn complete_level(&mut self) {
        self.score=self.score.saturating_add(250*u64::from(self.level));
        self.level=self.level.saturating_add(1);self.load_level();
    }
    fn advance_ball(&mut self,mut b:Ball)->Option<Ball>{
        let speed=(1.+f32::from(self.level.saturating_sub(1).min(12))*0.065)
            *(if self.slow>0 {0.65}else{1.});
        // Four substeps; the largest axis displacement is below half a cell.
        for _ in 0..4 {
            let nx=b.x+b.vx*speed/4.;
            if !(0.0..=f32::from(WIDTH-1)).contains(&nx) {b.vx=-b.vx;}
            else if self.hit(nx,b.y){b.vx=-b.vx;}else{b.x=nx;}
            let ny=b.y+b.vy*speed/4.;
            if ny<0. {b.vy=b.vy.abs();}
            else if b.vy>0. && b.y<PADDLE_Y as f32 && ny>=PADDLE_Y as f32 &&
                self.covered(b.x.round() as i16){
                let offset=((b.x-self.paddle)/f32::from(self.half())).clamp(-1.,1.);
                b.vx=if offset.abs()<0.15 {0.28*b.vx.signum()}else{offset*0.9};
                b.vy=-(0.56-0.18*offset.abs());self.combo=0;
            }else if ny>=HEIGHT as f32-0.5 {return None;}
            else if self.hit(b.x,ny){b.vy=-b.vy;}else{b.y=ny;}
            if self.remaining==0 {break;}
        }
        Some(b)
    }
    pub fn tick(&mut self){
        if self.paused||self.phase==Phase::Lost{return;}
        if self.hold>0||self.glide {self.paddle+=1.5*f32::from(self.direction);self.hold=self.hold.saturating_sub(1);self.clamp_paddle();}
        if self.phase==Phase::Serve {if let Some(b)=&mut self.balls[0]{b.x=self.paddle;}return;}
        self.wide=self.wide.saturating_sub(1);self.slow=self.slow.saturating_sub(1);self.clamp_paddle();
        for i in 0..MAX_BALLS {
            if let Some(b)=self.balls[i]{self.balls[i]=self.advance_ball(b);}
            if self.remaining==0 {self.complete_level();return;}
        }
        if self.ball_count()==0 {
            self.lives-=1;
            if self.lives==0 {self.phase=Phase::Lost;self.drops=[None;MAX_DROPS];}
            else {self.reset_serve();}
        }else{self.move_drops();}
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn stages_are_distinct_and_repeat_at_higher_difficulty(){
        let mut g=Game::default();let mut seen=std::collections::HashSet::new();
        for n in 1..=18 {g.level=n;g.load_level();assert!(g.remaining>0);assert!(g.remaining<=72);
            if n<=6 {assert!(seen.insert(g.bricks.map(Brick::glyph)));}
            assert!(g.bricks.iter().filter(|b|matches!(b,Brick::Solid(_))).count()==g.remaining as usize);}
    }
    #[test] fn armor_steel_combo_and_progression(){
        let mut g=Game::default();g.bricks=[Brick::Empty;72];g.bricks[0]=Brick::Solid(2);g.bricks[1]=Brick::Steel;g.remaining=1;
        assert!(g.hit(0.,2.));assert_eq!(g.bricks[0],Brick::Solid(1));assert_eq!(g.score,12);
        assert!(g.hit(5.,2.));assert_eq!(g.score,12);assert!(g.hit(0.,2.));assert_eq!(g.combo,2);
        g.launch();g.tick();assert_eq!(g.level,2);assert_eq!(g.phase,Phase::Serve);
        g.level=6;g.complete_level();assert_eq!(g.level,7);
    }
    #[test] fn power_caps_and_last_ball_loss(){
        let mut g=Game::default();g.launch();
        for _ in 0..8 {g.catch(Power::Multi);g.catch(Power::Life);}
        assert_eq!(g.ball_count(),6);assert_eq!(g.lives,5);
        g.catch(Power::Wide);g.catch(Power::Slow);assert_eq!((g.wide,g.slow),(450,300));
        g.balls=[None;6];g.balls[0]=Some(Ball{x:0.,y:17.49,vx:0.,vy:0.5});g.balls[1]=Some(Ball{x:30.,y:10.,vx:0.3,vy:-0.5});
        g.tick();assert_eq!(g.lives,5);assert_eq!(g.ball_count(),1);
        g.balls=[None;6];g.tick();assert_eq!(g.lives,4);assert_eq!(g.phase,Phase::Serve);
    }
    #[test] fn glide_stop_and_pause(){
        let mut g=Game::default();g.move_paddle(-1);for _ in 0..10{g.tick();}assert_eq!(g.paddle,24.);
        g.toggle_glide();g.move_paddle(1);for _ in 0..20{g.tick();}assert_eq!(g.paddle,54.);
        g.stop();g.tick();assert_eq!(g.paddle,54.);g.launch();g.toggle_pause();let before=g;g.tick();assert_eq!(g,before);
    }
    #[test] fn bounded_legal_trajectories_and_stage_one_clear(){
        // Legal paddle-only policy, including angle changes. No brick edits.
        let mut cleared=false;
        for seed in 1..=8 {
            let mut g=Game::new(seed); let mut rng=seed;let mut aim=0.;
            for tick in 0..30_000 {
                if g.phase==Phase::Lost{break;}
                if g.level>1 {cleared=true;break;}
                g.launch();
                if let Some(b)=g.balls.iter().flatten().min_by(|a,b|b.y.total_cmp(&a.y)).copied(){
                    if b.vy<0. || tick%90==0 {rng=rng.wrapping_mul(1664525).wrapping_add(1013904223);aim=(rng%9) as f32-4.;}
                    let mut x=b.x;
                    if b.vy>0. {x+=b.vx*((PADDLE_Y as f32-b.y)/b.vy).max(0.);}
                    while x<0.||x>59. {x=if x<0. {-x}else{118.-x};}
                    let target=(x+aim).clamp(5.,55.);
                    if (target-g.paddle).abs()>1.5 {g.move_paddle((target-g.paddle).signum() as i8);}else{g.stop();}
                }
                g.tick();
                assert!(g.ball_count()<=6);
                assert_eq!(g.remaining as usize,g.bricks.iter().filter(|b|matches!(b,Brick::Solid(_))).count());
                assert!(g.balls.iter().flatten().all(|b|(0.0..=59.0).contains(&b.x)&&(0.0..18.0).contains(&b.y)));
            }
        }
        assert!(cleared,"no legal policy cleared first stage");
    }
}
