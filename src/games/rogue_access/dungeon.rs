//! Original bounded, seeded dungeon engine. No external processes or files.
pub const W: usize = 37;
pub const H: usize = 19;
pub const LAST_DEPTH: u8 = 5;
const HP_MAX: u8 = 24;
const FOOD_MAX: u8 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos { pub x: usize, pub y: usize }
impl Pos {
    fn offset(self, dx:i32, dy:i32) -> Option<Self> {
        let x = self.x as i32+dx;
        let y = self.y as i32+dy;
        (x>=0 && y>=0 && x<W as i32 && y<H as i32)
            .then_some(Self{x:x as usize,y:y as usize})
    }
    fn distance(self, other:Self)->usize {
        self.x.abs_diff(other.x)+self.y.abs_diff(other.y)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile { Wall, Floor }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind { Coin, Potion, Ration }
impl ItemKind {
    pub fn symbol(self)->char {
        match self { Self::Coin=>'$', Self::Potion=>'!', Self::Ration=>'%' }
    }
}
#[derive(Clone, Copy)]
pub struct Item { pub pos:Pos, pub kind:ItemKind }
#[derive(Clone, Copy)]
pub struct Enemy { pub pos:Pos, hp:u8, pub symbol:char, damage:u8 }

#[derive(Clone, Copy)]
struct Rng(u64);
impl Rng {
    fn next(&mut self, n:usize)->usize {
        self.0 ^= self.0<<13; self.0 ^= self.0>>7; self.0 ^= self.0<<17;
        (self.0 % n as u64) as usize
    }
}
pub struct Floor {
    pub tiles:[[Tile;W];H],
    pub entry:Pos,
    pub exit:Pos,
    pub items:Vec<Item>,
    pub enemies:Vec<Enemy>,
}
impl Floor {
    fn generate(rng:&mut Rng, depth:u8)->Self {
        let mut tiles=[[Tile::Wall;W];H];
        let mut centers=[Pos{x:0,y:0};6];
        // Six variable-size rooms joined by a guaranteed connected backbone.
        for row in 0..2 {
            for col in 0..3 {
                let x=1+col*12+rng.next(2);
                let y=1+row*8+rng.next(2);
                let w=5+rng.next(5);
                let h=4+rng.next(3);
                for iy in y..y+h {
                    for ix in x..x+w { tiles[iy][ix]=Tile::Floor; }
                }
                centers[row*3+col]=Pos{x:x+w/2,y:y+h/2};
            }
        }
        for edge in [(0,1),(1,2),(0,3),(1,4),(2,5),(3,4),(4,5)] {
            let a=centers[edge.0]; let b=centers[edge.1];
            for x in a.x.min(b.x)..=a.x.max(b.x) { tiles[a.y][x]=Tile::Floor; }
            for y in a.y.min(b.y)..=a.y.max(b.y) { tiles[y][b.x]=Tile::Floor; }
        }
        let entry=centers[0]; let exit=centers[5];
        let mut available=Vec::new();
        for y in 1..H-1 { for x in 1..W-1 {
            let p=Pos{x,y};
            if tiles[y][x]==Tile::Floor && p!=entry && p!=exit && p.distance(entry)>4 {
                available.push(p);
            }
        }}
        let mut items=Vec::new();
        for kind in [ItemKind::Coin,ItemKind::Coin,ItemKind::Coin,ItemKind::Potion,
                     ItemKind::Potion,ItemKind::Ration,ItemKind::Ration] {
            let i=rng.next(available.len()); let pos=available.swap_remove(i);
            items.push(Item{pos,kind});
        }
        let mut enemies=Vec::new();
        for i in 0..usize::from(depth)+2 {
            let index=rng.next(available.len()); let pos=available.swap_remove(index);
            let tough=i%3==2;
            enemies.push(Enemy{pos,hp:if tough {6+depth/2}else{3+depth/2},
                symbol:if tough {'G'}else{'s'},damage:if tough{2}else{1}});
        }
        Self{tiles,entry,exit,items,enemies}
    }
    fn walkable(&self,p:Pos)->bool { self.tiles[p.y][p.x]==Tile::Floor }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status { Playing, Dead, Cleared }
pub struct Game {
    pub floor:Floor, pub player:Pos, pub depth:u8, pub hp:u8, pub food:u8,
    pub turns:u64, pub kills:u64, pub coins:u64, pub status:Status,
    pub known:[[bool;W];H], pub message:&'static str, rng:Rng,
}
impl Game {
    pub fn new(seed:u64)->Self {
        let mut rng=Rng(seed.max(1)); let floor=Floor::generate(&mut rng,1);
        let player=floor.entry;
        let mut game=Self{floor,player,depth:1,hp:HP_MAX,food:FOOD_MAX,
            turns:0,kills:0,coins:0,status:Status::Playing,known:[[false;W];H],
            message:"Find the stairs. Reach the archive on depth 5.",rng};
        game.reveal(); game
    }
    pub fn score(&self)->u64 {
        self.kills.saturating_mul(20).saturating_add(self.coins.saturating_mul(10))
            .saturating_add(u64::from(self.depth-1)*100)
            .saturating_add(if self.status==Status::Cleared{500}else{0})
    }
    pub fn visible(&self,p:Pos)->bool { self.player.distance(p)<=6 }
    fn reveal(&mut self) {
        for y in 0..H { for x in 0..W {
            if self.visible(Pos{x,y}) { self.known[y][x]=true; }
        }}
    }
    pub fn cell(&self,p:Pos)->char {
        if self.player==p { return '@'; }
        if !self.known[p.y][p.x] { return ' '; }
        if self.visible(p) {
            if let Some(e)=self.floor.enemies.iter().find(|e|e.pos==p) { return e.symbol; }
            if let Some(i)=self.floor.items.iter().find(|i|i.pos==p) { return i.kind.symbol(); }
        }
        if p==self.floor.exit { return '>'; }
        match self.floor.tiles[p.y][p.x] {Tile::Wall=>'#',Tile::Floor=>'.'}
    }
    /// A valid command consumes one turn. Unknown keys consume none.
    pub fn command(&mut self,key:u8)->bool {
        if self.status!=Status::Playing { return false; }
        let dir=match key.to_ascii_lowercase() {
            b'h'|b'a'=>Some((-1,0)), b'l'|b'd'=>Some((1,0)),
            b'k'|b'w'=>Some((0,-1)), b'j'|b's'=>Some((0,1)),
            b'y'=>Some((-1,-1)), b'u'=>Some((1,-1)),
            b'b'=>Some((-1,1)), b'n'=>Some((1,1)),
            b'.'=>None,
            b'>'=>{
                if self.player!=self.floor.exit { self.message="Stand on > to descend."; return true; }
                if self.depth==LAST_DEPTH { self.status=Status::Cleared; self.message="Archive recovered."; return true; }
                self.depth+=1;
                self.floor=Floor::generate(&mut self.rng,self.depth);
                self.player=self.floor.entry;
                self.known=[[false;W];H];
                self.hp=self.hp.saturating_add(5).min(HP_MAX);
                self.food=self.food.saturating_add(20).min(FOOD_MAX);
                self.turns=self.turns.saturating_add(1);
                self.message="A new depth. Vitality restored.";
                self.reveal();
                return true;
            }
            _=>return false,
        };
        self.message="You wait.";
        if let Some((dx,dy))=dir {
            if let Some(next)=self.player.offset(dx,dy) {
                // Diagonal movement cannot squeeze through two blocking walls.
                let corner_ok=dx==0 || dy==0 ||
                    (self.floor.walkable(self.player.offset(dx,0).unwrap()) &&
                     self.floor.walkable(self.player.offset(0,dy).unwrap()));
                if corner_ok && self.floor.walkable(next) {
                    if let Some(i)=self.floor.enemies.iter().position(|e|e.pos==next) {
                        let damage=3+self.rng.next(3) as u8;
                        self.floor.enemies[i].hp=self.floor.enemies[i].hp.saturating_sub(damage);
                        if self.floor.enemies[i].hp==0 {
                            self.floor.enemies.swap_remove(i); self.kills+=1; self.message="Sentinel defeated.";
                            self.player=next;
                        } else { self.message="You strike a sentinel."; }
                    } else { self.player=next; self.message="You move."; }
                } else {self.message="A wall blocks you.";}
            }
        }
        if let Some(i)=self.floor.items.iter().position(|i|i.pos==self.player) {
            match self.floor.items.swap_remove(i).kind {
                ItemKind::Coin=>{self.coins+=1;self.message="Data token collected.";},
                ItemKind::Potion=>{self.hp=self.hp.saturating_add(8).min(HP_MAX);self.message="Restorative tonic.";},
                ItemKind::Ration=>{self.food=self.food.saturating_add(50).min(FOOD_MAX);self.message="Ration consumed.";},
            }
        }
        self.turns=self.turns.saturating_add(1);
        self.food=self.food.saturating_sub(1);
        if self.food==0 && self.turns%5==0 {self.hp=self.hp.saturating_sub(1);}
        if self.turns%2==0 && self.hp>0 {self.enemies_act();}
        if self.hp==0 {self.status=Status::Dead;self.message="Your journey ends.";}
        self.reveal(); true
    }
    fn enemies_act(&mut self) {
        // Fixed-size BFS gives pursuing enemies a legal route without recursive search.
        use std::collections::VecDeque;
        let mut distance=[[u16::MAX;W];H];
        let mut q=VecDeque::new();
        distance[self.player.y][self.player.x]=0; q.push_back(self.player);
        while let Some(p)=q.pop_front() {
            let d=distance[p.y][p.x];
            if d>=8 {continue;}
            for (dx,dy) in [(-1,0),(1,0),(0,-1),(0,1)] {
                if let Some(n)=p.offset(dx,dy) {
                    if self.floor.walkable(n) && distance[n.y][n.x]==u16::MAX {
                        distance[n.y][n.x]=d+1; q.push_back(n);
                    }
                }
            }
        }
        for i in 0..self.floor.enemies.len() {
            let pos=self.floor.enemies[i].pos;
            let d=distance[pos.y][pos.x];
            if d==1 {
                self.hp=self.hp.saturating_sub(self.floor.enemies[i].damage);
                self.message="A sentinel wounds you.";
                if self.hp==0 {break;}
            } else if d<=8 {
                for (dx,dy) in [(-1,0),(1,0),(0,-1),(0,1)] {
                    if let Some(n)=pos.offset(dx,dy) {
                        if distance[n.y][n.x]<d && n!=self.player &&
                           !self.floor.enemies.iter().any(|e|e.pos==n) {
                            self.floor.enemies[i].pos=n;break;
                        }
                    }
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashSet,VecDeque};
    #[test]
    fn seeded_floors_connected_bounded_and_no_overlapping_spawns() {
        for seed in 1..=64 {
            let mut rng=Rng(seed);
            for depth in 1..=LAST_DEPTH {
                let floor=Floor::generate(&mut rng,depth);
                let mut reached=HashSet::new();
                let mut queue=VecDeque::from([floor.entry]);
                while let Some(p)=queue.pop_front() {
                    if !reached.insert((p.x,p.y)) {continue;}
                    for (dx,dy) in [(-1,0),(1,0),(0,-1),(0,1)] {
                        if let Some(n)=p.offset(dx,dy) {
                            if floor.walkable(n) && !reached.contains(&(n.x,n.y)) {queue.push_back(n);}
                        }
                    }
                }
                assert!(reached.contains(&(floor.exit.x,floor.exit.y)));
                for y in 0..H {for x in 0..W {
                    if floor.tiles[y][x]==Tile::Floor {assert!(reached.contains(&(x,y)));}
                    if x==0||y==0||x==W-1||y==H-1 {assert_eq!(floor.tiles[y][x],Tile::Wall);}
                }}
                let mut occupied=HashSet::from([(floor.entry.x,floor.entry.y),(floor.exit.x,floor.exit.y)]);
                for i in &floor.items {assert!(occupied.insert((i.pos.x,i.pos.y)));}
                for e in &floor.enemies {assert!(occupied.insert((e.pos.x,e.pos.y)));}
            }
        }
    }
    #[test]
    fn progression_and_scoring_are_event_derived() {
        let mut g=Game::new(1);
        assert_eq!(g.score(),0);
        assert!(!g.command(b'!')); assert_eq!(g.turns,0);
        assert!(g.command(b'>')); assert_eq!(g.depth,1);
        for expected in 2..=LAST_DEPTH {g.player=g.floor.exit;assert!(g.command(b'>'));assert_eq!(g.depth,expected);}
        g.player=g.floor.exit;assert!(g.command(b'>'));assert_eq!(g.status,Status::Cleared);
        assert_eq!(g.score(),900);
    }
    #[test]
    fn turn_based_death_and_item_collection() {
        let mut g=Game::new(4); g.floor.enemies.clear(); g.floor.items.clear();
        g.floor.items.push(Item{pos:g.player,kind:ItemKind::Coin});
        assert!(g.command(b'.'));assert_eq!(g.score(),10);assert_eq!(g.turns,1);
        g.hp=1;g.food=0;g.turns=4;
        assert!(g.command(b'.'));assert_eq!(g.status,Status::Dead);
        assert!(!g.command(b'.'));
    }
}
