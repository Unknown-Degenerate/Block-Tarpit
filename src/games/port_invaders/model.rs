//! Original bounded formation shooter. All game state is local to the session.
pub const WIDTH: i32 = 39;
pub const HEIGHT: i32 = 15;
pub const PLAYER_Y: i32 = HEIGHT-1;
pub const WAVES: u16 = 18;
pub const FRAME_MS: u64 = 100;
const MAX_SHOTS: usize = 16;
const MAX_PLAYER_SHOTS:usize=2;
const FIRE_COOLDOWN:u8=6; // 600ms, independent of input rate or wave transitions.
type Shields=[[u8;WIDTH as usize];HEIGHT as usize];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Phase { Playing, Won, Lost }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Action { pub direction:i8, pub fire:bool, pub pulse:bool }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Kind { Scout, Guard, Relay, Core }
#[derive(Clone,Copy,Debug)]
struct Enemy { x:i32,y:i32,hp:u8,kind:Kind }
#[derive(Clone,Copy,Debug)]
struct Shot { x:i32,y:i32 }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Event { None, Hit, Breach, Wave, Pulse }

pub struct Game {
    pub x:i32,pub lives:u8,pub wave:u16,pub cleared:u16,pub score:u64,
    pub moves:u64,pub fired:u64,pub pulses:u8,pub phase:Phase,pub event:Event,
    tick:u64,wave_tick:u64,seed:u64,dir:i32,cooldown:u8,invulnerable:u8,
    enemies:Vec<Enemy>,friendly:Vec<Shot>,hostile:Vec<Shot>,
    shields:Shields,initial_enemies:usize,move_clock:u64,
}
impl Game {
    pub fn new(seed:u64)->Self {
        let mut g=Self{x:WIDTH/2,lives:3,wave:1,cleared:0,score:0,moves:0,fired:0,pulses:1,
            phase:Phase::Playing,event:Event::None,tick:0,wave_tick:0,seed:seed.max(1),dir:1,
            cooldown:0,invulnerable:0,shields:[[0;WIDTH as usize];HEIGHT as usize],initial_enemies:0,move_clock:0,enemies:Vec::with_capacity(32),friendly:Vec::with_capacity(MAX_SHOTS),hostile:Vec::with_capacity(MAX_SHOTS)};
        g.setup_wave();g
    }
    fn random(&mut self)->u64 {
        self.seed^=self.seed<<13;self.seed^=self.seed>>7;self.seed^=self.seed<<17;self.seed
    }
    pub fn chapter(&self)->&'static str {
        match self.wave {1..=6=>"PERIMETER",7..=12=>"RELAY BELT",_=>"CORE NETWORK"}
    }
    pub fn enemies(&self)->usize {self.enemies.len()}
    pub fn core_hp(&self)->Option<u8> {self.enemies.iter().find(|e|e.kind==Kind::Core).map(|e|e.hp)}
    fn setup_wave(&mut self) {
        self.enemies.clear();self.friendly.clear();self.hostile.clear();
        self.wave_tick=0;self.move_clock=0;self.dir=if self.wave%2==1 {1}else{-1};
        self.pulses=if self.wave%6==0 {2}else{1};
        self.invulnerable=8;
        // Restore three original, destructible bunkers at each new wave.
        self.shields=[[0;WIDTH as usize];HEIGHT as usize];
        for center in [7usize,19,31] {
            for x in center-2..=center+2 {self.shields[(PLAYER_Y-4) as usize][x]=3;}
            for x in [center-2,center+2] {self.shields[(PLAYER_Y-3) as usize][x]=2;}
        }
        if self.wave%6==0 {
            self.enemies.push(Enemy{x:WIDTH/2,y:1,hp:6+(self.wave/6) as u8*3,kind:Kind::Core});
            for (i,x) in [8,13,25,30].into_iter().enumerate() {
                self.enemies.push(Enemy{x,y:3+(i%2) as i32,hp:2,kind:Kind::Guard});
            }
        } else {
            let rows=if self.wave<4 {2}else if self.wave<10 {3}else{4};
            let columns=if self.wave<7 {5}else{6};
            for r in 0..rows {for c in 0..columns {
                // Six internally generated patterns, alternating spacing and
                // asymmetric notches; no imported formation layouts.
                let v=(self.wave as i32+r*3+c*5)%6;
                if self.wave>2 && v==0 && r>0 {continue;}
                let x=7+c*4+if r%2==1 {2}else{0};
                let y=1+r*2;
                let kind=if self.wave>=8 && v==1 {Kind::Relay}
                    else if self.wave>=4 && (v==2||v==3) {Kind::Guard}
                    else {Kind::Scout};
                self.enemies.push(Enemy{x,y,hp:if kind==Kind::Guard{2}else{1},kind});
            }}
        }
        self.initial_enemies=self.enemies.len();
    }
    pub fn animation_phase(&self)->bool {self.tick/4%2==1}
    pub fn shield_health(&self)->u32 {
        self.shields.iter().flatten().map(|&hp|u32::from(hp)).sum()
    }
    pub fn laser_ready(&self)->bool{self.cooldown==0&&self.friendly.len()<MAX_PLAYER_SHOTS}
    fn strike_shield(shields:&mut Shields,shot:Shot)->bool{
        if !(0..WIDTH).contains(&shot.x)||!(0..HEIGHT).contains(&shot.y){return false;}
        let hp=&mut shields[shot.y as usize][shot.x as usize];
        if *hp==0{return false;}
        *hp-=1;true
    }
    fn absorb_hostile(&mut self){
        self.hostile.retain(|&shot|!Self::strike_shield(&mut self.shields,shot));
    }
    fn movement_interval(&self)->u64 {
        let base=8u64.saturating_sub((self.wave as u64-1)/4).max(4);
        let initial=self.initial_enemies.max(1) as u64;
        let remaining=self.enemies.len().max(1) as u64;
        // Progressively shorten movement delays as the formation thins.
        // Keep a finite 200ms minimum, including a lone survivor.
        if initial<=1 {return base;}
        2+(base-2)*(remaining.min(initial)-1)/(initial-1)
    }
    fn fire_interval(&self)->u64 {(20u64.saturating_sub(self.wave as u64/2)).max(9)}
    fn hurt(&mut self) {
        if self.invulnerable==0 {
            self.lives-=1;self.event=Event::Hit;self.invulnerable=15;
            if self.lives==0 {self.phase=Phase::Lost;}
        }
    }
    fn resolve_hits(&mut self) {
        let mut i=0;
        while i<self.friendly.len() {
            let shot=self.friendly[i];
            if Self::strike_shield(&mut self.shields,shot){
                self.friendly.remove(i);continue;
            }
            if let Some(j)=self.enemies.iter().position(|e|e.x==shot.x&&e.y==shot.y) {
                self.friendly.remove(i);
                self.enemies[j].hp-=1;
                if self.enemies[j].hp==0 {
                    let enemy=self.enemies.remove(j);
                    self.score+=match enemy.kind {Kind::Scout=>50,Kind::Guard=>100,Kind::Relay=>150,Kind::Core=>800};
                }
            } else {i+=1;}
        }
    }
    fn fire_enemies(&mut self) {
        if self.enemies.is_empty()||self.hostile.len()>=MAX_SHOTS {return;}
        let entropy=self.random();
        let i=if entropy%3==0 {(entropy as usize)%self.enemies.len()} else {
            self.enemies.iter().enumerate().min_by_key(|(_,e)|(e.x-self.x).abs()).unwrap().0
        };
        let chosen=self.enemies[i];
        // Fire only from the lowest live ship in that column.
        let shooter=*self.enemies.iter().filter(|e|e.x==chosen.x).max_by_key(|e|e.y).unwrap();
        let mut offsets=[0,0,0];let count=match shooter.kind {
            Kind::Core=>{offsets=[-2,0,2];3},Kind::Relay=>{offsets=[0,if self.x>=shooter.x {2}else{-2},0];2},_=>1
        };
        for &offset in &offsets[..count] {
            let x=shooter.x+offset;
            if (0..WIDTH).contains(&x)&&self.hostile.len()<MAX_SHOTS {
                self.hostile.push(Shot{x,y:shooter.y+1});
            }
        }
    }
    pub fn step(&mut self,action:Action) {
        if self.phase!=Phase::Playing {return;}
        self.event=Event::None;self.tick+=1;self.wave_tick+=1;
        self.cooldown=self.cooldown.saturating_sub(1);self.invulnerable=self.invulnerable.saturating_sub(1);
        let nx=(self.x+action.direction.clamp(-1,1) as i32).clamp(0,WIDTH-1);
        if nx!=self.x {self.moves+=1;self.x=nx;}
        if action.pulse&&self.pulses>0 {
            self.pulses-=1;
            self.hostile.retain(|s|(s.x-self.x).abs()>4);
            self.event=Event::Pulse;
        }
        if action.fire&&self.laser_ready() {
            self.friendly.push(Shot{x:self.x,y:PLAYER_Y-1});
            self.fired+=1;self.cooldown=FIRE_COOLDOWN;
        }
        self.resolve_hits();
        for shot in &mut self.friendly {shot.y-=1;}
        self.friendly.retain(|s|s.y>=0);
        self.resolve_hits();
        self.move_clock+=1;
        if !self.enemies.is_empty()&&self.move_clock>=self.movement_interval() {
            self.move_clock=0;
            if self.enemies.iter().any(|e|!(0..WIDTH).contains(&(e.x+self.dir))) {
                self.dir=-self.dir;
                for e in &mut self.enemies {e.y+=1;}
            } else {for e in &mut self.enemies {e.x+=self.dir;}}
            for e in &self.enemies {
                if (0..HEIGHT).contains(&e.y){self.shields[e.y as usize][e.x as usize]=0;}
            }
            self.resolve_hits();
        }
        self.absorb_hostile();
        if self.tick%2==0 {for shot in &mut self.hostile {shot.y+=1;}}
        self.absorb_hostile();
        let hit=self.hostile.iter().any(|s|s.y>=PLAYER_Y&&s.x==self.x);
        self.hostile.retain(|s|s.y<PLAYER_Y);
        if hit {self.hurt();}
        if self.phase==Phase::Lost {return;}
        if self.enemies.iter().any(|e|e.y>=PLAYER_Y-1) {
            // A breach costs a life, but preserves enemy damage/kills so it
            // cannot be used to farm scores by repeatedly resetting a wave.
            self.lives-=1;self.event=Event::Breach;
            if self.lives==0 {self.phase=Phase::Lost;return;}
            let top=self.enemies.iter().map(|e|e.y).min().unwrap_or(1);
            for e in &mut self.enemies {e.y-=top-1;}
            self.hostile.clear();self.friendly.clear();self.invulnerable=15;
        }
        if self.wave_tick%self.fire_interval()==0 {self.fire_enemies();self.absorb_hostile();}
        if self.enemies.is_empty() {
            self.cleared+=1;self.score+=200*self.wave as u64;self.event=Event::Wave;
            if self.cleared==WAVES {self.phase=Phase::Won;}
            else {self.wave+=1;self.setup_wave();}
        }
    }
    pub fn glyph(&self,x:i32,y:i32)->char {
        if y==PLAYER_Y&&x==self.x {'^'}
        else if let Some(e)=self.enemies.iter().find(|e|e.x==x&&e.y==y) {
            match e.kind {Kind::Scout=>'v',Kind::Guard=>if e.hp>1 {'H'}else{'h'},Kind::Relay=>'r',Kind::Core=>'O'}
        } else if self.shields[y as usize][x as usize]>0 {match self.shields[y as usize][x as usize]{3=>'#',2=>'+',_=>'.'}}
        else if self.friendly.iter().any(|s|s.x==x&&s.y==y) {'|'}
        else if self.hostile.iter().any(|s|s.x==x&&s.y==y) {'!'}
        else {' '}
    }
    // Predict the fleet's horizontal movement over a single projectile
    // flight. Legal player inputs only; no direct damage or invulnerability.
    fn predicted_x(&self,e:Enemy)->i32 {
        let interval=self.movement_interval();
        let ahead=(PLAYER_Y-e.y-2).max(0) as u64;
        let steps=(self.move_clock+ahead)/interval;
        let min=self.enemies.iter().map(|e|e.x).min().unwrap_or(0);
        let max=self.enemies.iter().map(|e|e.x).max().unwrap_or(WIDTH-1);
        let mut dx=0;let mut dir=self.dir;
        for _ in 0..steps {
            if min+dx+dir<0||max+dx+dir>=WIDTH {dir=-dir;}else{dx+=dir;}
        }
        e.x+dx
    }
    pub fn bot_action(&self)->Action {
        let target=self.enemies.iter().map(|&e|(e,self.predicted_x(e)))
            .min_by_key(|(e,x)|((self.x-*x).abs()*3-e.y,if e.kind==Kind::Core{0}else{1}))
            .map_or(self.x,|(_,x)|x);
        let risk=|x:i32| self.hostile.iter().filter(|s|s.x==x&&s.y>=PLAYER_Y-5)
            .map(|s|10+(s.y-PLAYER_Y+5)*15).sum::<i32>();
        let direction=[-1i8,0,1].into_iter().filter(|&d|(0..WIDTH).contains(&(self.x+d as i32)))
            .min_by_key(|&d| {
                let x=self.x+d as i32;
                risk(x)*10+(target-x).abs()*3+d.abs() as i32
            }).unwrap_or(0);
        Action{direction,fire:self.laser_ready(),pulse:self.pulses>0&&risk(self.x+direction as i32)>0&&self.invulnerable==0}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn firing_rate_cannot_be_bypassed_by_wave_change_or_spam(){
        let mut g=Game::new(1);
        g.step(Action{fire:true,..Action::default()});
        assert_eq!(g.fired,1);
        g.wave+=1;g.setup_wave();
        assert!(!g.laser_ready());
        for _ in 0..FIRE_COOLDOWN-1 {g.step(Action{fire:true,..Action::default()});assert_eq!(g.fired,1);}
        g.step(Action{fire:true,..Action::default()});
        assert_eq!(g.fired,2);
        for _ in 0..100 {g.step(Action{fire:true,..Action::default()});assert!(g.friendly.len()<=MAX_PLAYER_SHOTS);}
        assert!(g.fired<=1+106/6);
    }
    #[test]fn bunker_cells_absorb_both_lasers_and_hostile_shots(){
        let mut g=Game::new(1);let y=PLAYER_Y-4;let x=7;
        let initial=g.shield_health();
        g.friendly.push(Shot{x,y});g.resolve_hits();
        assert!(g.friendly.is_empty());assert_eq!(g.glyph(x,y),'+');
        g.hostile.push(Shot{x,y});g.absorb_hostile();
        assert!(g.hostile.is_empty());assert_eq!(g.glyph(x,y),'.');
        g.hostile.push(Shot{x,y});g.absorb_hostile();
        assert_eq!(g.glyph(x,y),' ');assert_eq!(g.shield_health(),initial-3);
        g.friendly.push(Shot{x,y});g.resolve_hits();assert_eq!(g.friendly.len(),1);
        g.setup_wave();assert_eq!(g.shield_health(),initial);
    }
    #[test]fn formation_accelerates_monotonically_as_ships_are_destroyed(){
        let mut g=Game::new(1);
        let first=g.movement_interval();let mut prev=first;
        while g.enemies.len()>1 {
            g.enemies.pop();
            let next=g.movement_interval();assert!(next<=prev);assert!(next>=2);prev=next;
        }
        assert_eq!(prev,2);assert!(prev<first);
    }
    #[test]fn all_waves_unique_bounded_and_progressive() {
        let mut g=Game::new(1);
        for wave in 1..=WAVES {
            g.wave=wave;g.setup_wave();
            assert!(!g.enemies.is_empty()&&g.enemies.len()<=32);
            assert!(g.enemies.iter().all(|e|(0..WIDTH).contains(&e.x)&&e.y<PLAYER_Y));
            assert_eq!(g.core_hp().is_some(),wave%6==0);
            for (i,e) in g.enemies.iter().enumerate(){assert!(!g.enemies[..i].iter().any(|o|o.x==e.x&&o.y==e.y));}
        }
        assert!(g.movement_interval()<Game::new(1).movement_interval());
    }
    #[test]fn hits_guard_and_score_once() {
        let mut g=Game::new(1);g.enemies=vec![Enemy{x:10,y:5,hp:2,kind:Kind::Guard}];
        g.friendly.push(Shot{x:10,y:5});g.resolve_hits();assert_eq!(g.enemies[0].hp,1);assert_eq!(g.score,0);
        g.friendly.push(Shot{x:10,y:5});g.resolve_hits();assert!(g.enemies.is_empty());assert_eq!(g.score,100);
        g.resolve_hits();assert_eq!(g.score,100);
    }
    #[test]fn pulse_and_hit_rules() {
        let mut g=Game::new(1);g.invulnerable=0;g.tick=1;
        g.hostile.push(Shot{x:g.x,y:PLAYER_Y-1});
        g.step(Action{pulse:true,..Action::default()});assert_eq!(g.lives,3);assert_eq!(g.pulses,0);
        g.tick=3;g.hostile.push(Shot{x:g.x,y:PLAYER_Y-1});g.step(Action::default());assert_eq!(g.lives,2);
        g.tick=5;g.hostile.push(Shot{x:g.x,y:PLAYER_Y-1});g.step(Action::default());assert_eq!(g.lives,2);
    }
    #[test]fn breach_preserves_damage_and_cannot_farm_kills() {
        let mut g=Game::new(1);g.enemies=vec![Enemy{x:10,y:PLAYER_Y-1,hp:1,kind:Kind::Guard}];g.score=100;
        g.step(Action::default());assert_eq!((g.lives,g.enemies[0].hp,g.enemies[0].y,g.score),(2,1,1,100));
    }
    #[test]fn input_and_projectiles_bounded() {
        let mut g=Game::new(1);
        for _ in 0..500 {g.step(Action{direction:127,fire:true,pulse:true});assert!(g.x<WIDTH&&g.friendly.len()<=MAX_SHOTS&&g.hostile.len()<=MAX_SHOTS);}
        assert!(g.fired<=84);
    }
    #[test]fn legal_bots_clear_campaign() {
        for seed in 1..=8 {
            let mut g=Game::new(seed);
            for _ in 0..17_000 {
                if g.phase!=Phase::Playing {break;}
                g.step(g.bot_action());
            }
            assert_eq!(g.phase,Phase::Won,"seed {seed}, wave {}, lives {}, score {}",g.wave,g.lives,g.score);
            assert_eq!(g.cleared,WAVES);
        }
    }
}
