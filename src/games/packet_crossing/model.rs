//! Original traffic puzzle: deterministic, bounded lanes and legal bot planning.
use std::collections::VecDeque;

pub const WIDTH: usize = 33;
pub const HEIGHT: usize = 15;
pub const RELAY: usize = 7;
pub const STAGES: u16 = 12;
pub const FRAME_MS: u64 = 100;
const CELLS: usize = WIDTH * HEIGHT;
const HORIZON: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move { Up, Down, Left, Right, Wait }
const MOVES: [Move; 5] = [Move::Up, Move::Left, Move::Right, Move::Down, Move::Wait];

impl Move {
    fn destination(self, x: usize, y: usize) -> Option<(usize, usize)> {
        match self {
            Self::Up => y.checked_sub(1).map(|y| (x, y)),
            Self::Down => (y + 1 < HEIGHT).then_some((x, y + 1)),
            Self::Left => x.checked_sub(1).map(|x| (x, y)),
            Self::Right => (x + 1 < WIDTH).then_some((x + 1, y)),
            Self::Wait => Some((x, y)),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Playing, Won, Lost }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event { None, Collision, Relay, Delivery }

#[derive(Clone, Copy)]
struct Lane { period: usize, length: usize, interval: u64, offset: usize, right: bool }
impl Lane {
    fn occupied(self, x: usize, tick: u64) -> bool {
        let shift = (tick / self.interval % self.period as u64) as usize;
        let position = if self.right { x + self.period - shift } else { x + shift };
        (position + self.offset) % self.period < self.length
    }
}
fn random(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

pub struct Game {
    pub x: usize, pub y: usize, pub tick: u64, pub gate: usize,
    pub stage: u16, pub lives: u8, pub delivered: u16,
    pub moves: u64, pub score: u64, pub phase: Phase, pub event: Event,
    lanes: [Lane; HEIGHT], seed: u64, furthest: usize, checkpoint: bool,
}
impl Game {
    pub fn new(seed: u64) -> Self {
        let mut g = Self {
            x: WIDTH / 2, y: HEIGHT - 1, tick: 0, gate: WIDTH / 2,
            stage: 1, lives: 3, delivered: 0, moves: 0, score: 0,
            phase: Phase::Playing, event: Event::None,
            lanes: [Lane { period: 9, length: 0, interval: 7, offset: 0, right: true }; HEIGHT],
            seed: seed.max(1), furthest: HEIGHT - 1, checkpoint: false,
        };
        g.setup_stage();
        g
    }
    fn setup_stage(&mut self) {
        self.x = WIDTH / 2;
        self.y = HEIGHT - 1;
        self.furthest = self.y;
        self.checkpoint = false;
        self.gate = 1 + (random(&mut self.seed) % (WIDTH as u64 - 2)) as usize;
        for (y, lane) in self.lanes.iter_mut().enumerate() {
            let period = 8 + (random(&mut self.seed) % 3) as usize;
            *lane = Lane {
                period, length: if Self::safe(y) { 0 } else { 2 + (self.stage as usize - 1) / 4 },
                interval: 7 + (y % 3) as u64 - ((self.stage - 1) / 2) as u64,
                offset: (random(&mut self.seed) % period as u64) as usize,
                right: (y + self.stage as usize) % 2 == 0,
            };
        }
    }
    pub fn safe(y: usize) -> bool { y == 0 || y == RELAY || y == HEIGHT - 1 }
    pub fn occupied(&self, x: usize, y: usize, tick: u64) -> bool { self.lanes[y].occupied(x, tick) }
    pub fn traffic_glyph(&self, x: usize, y: usize) -> char {
        if self.occupied(x, y, self.tick) { if self.lanes[y].right { '>' } else { '<' } }
        else { ' ' }
    }
    fn goal(&self, x: usize, y: usize) -> bool { y == 0 && x.abs_diff(self.gate) <= 1 }
    fn collision(&mut self) {
        self.lives -= 1;
        self.event = Event::Collision;
        if self.lives == 0 { self.phase = Phase::Lost; }
        self.x = WIDTH / 2;
        self.y = if self.checkpoint { RELAY } else { HEIGHT - 1 };
    }
    pub fn step(&mut self, action: Move) {
        if self.phase != Phase::Playing { return; }
        self.event = Event::None;
        let (x, y) = action.destination(self.x, self.y).unwrap_or((self.x, self.y));
        if (x, y) != (self.x, self.y) { self.moves += 1; }
        let blocked = self.occupied(x, y, self.tick);
        self.tick += 1;
        if blocked || self.occupied(x, y, self.tick) {
            self.collision();
            return;
        }
        self.x = x;
        self.y = y;
        if y < self.furthest {
            self.score += ((self.furthest - y) * 10) as u64;
            self.furthest = y;
        }
        if y == RELAY && !self.checkpoint {
            self.checkpoint = true;
            self.event = Event::Relay;
        }
        if self.goal(x, y) {
            self.delivered += 1;
            self.score += 100 + 50 * self.stage as u64;
            self.event = Event::Delivery;
            if self.delivered == STAGES { self.phase = Phase::Won; }
            else { self.stage += 1; self.setup_stage(); }
        }
    }
    /// Time-expanded BFS through exactly the same traffic collision rules as
    /// human movement. Bounds: 65 * 495 states, reused path between frames.
    pub fn plan(&self) -> VecDeque<Move> {
        let mut parents = vec![usize::MAX; (HORIZON + 1) * CELLS];
        let mut actions = vec![Move::Wait; parents.len()];
        let start = self.y * WIDTH + self.x;
        parents[start] = start;
        let mut queue = VecDeque::from([start]);
        let mut best = start;
        let rank = |x: usize, y: usize| y * WIDTH + x.abs_diff(self.gate).saturating_sub(1);
        let mut best_rank = rank(self.x, self.y);
        while let Some(node) = queue.pop_front() {
            let t = node / CELLS;
            let x = node % WIDTH;
            let y = (node % CELLS) / WIDTH;
            if self.goal(x, y) && t > 0 { best = node; break; }
            let r = rank(x, y);
            if r < best_rank { best_rank = r; best = node; }
            if t == HORIZON { continue; }
            for action in MOVES {
                let Some((nx, ny)) = action.destination(x, y) else { continue; };
                let next = (t + 1) * CELLS + ny * WIDTH + nx;
                if parents[next] != usize::MAX { continue; }
                let tick = self.tick + t as u64;
                if self.occupied(nx, ny, tick) || self.occupied(nx, ny, tick + 1) { continue; }
                parents[next] = node;
                actions[next] = action;
                queue.push_back(next);
            }
        }
        let mut result = VecDeque::new();
        while best != start {
            result.push_front(actions[best]);
            best = parents[best];
        }
        if result.is_empty() {
            // No forward progress in this bounded search. Still obey collision
            // rules; avoid choosing a fatal wait where a safe step exists.
            let action = MOVES.into_iter().find(|a| a.destination(self.x, self.y)
                .is_some_and(|(x, y)| !self.occupied(x, y, self.tick) && !self.occupied(x, y, self.tick + 1)));
            result.push_back(action.unwrap_or(Move::Wait));
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_rows_and_progressive_traffic() {
        let mut g = Game::new(7);
        let first = g.lanes[1];
        for stage in 1..=STAGES {
            g.stage = stage; g.setup_stage();
            for t in 0..100 {
                for y in [0, RELAY, HEIGHT - 1] { assert!((0..WIDTH).all(|x| !g.occupied(x, y, t))); }
                for y in 1..HEIGHT - 1 {
                    if !Game::safe(y) { assert!((0..WIDTH).any(|x| !g.occupied(x, y, t))); }
                }
            }
        }
        assert!(g.lanes[1].interval < first.interval);
        assert!(g.lanes[1].length > first.length);
    }
    #[test]
    fn collision_and_checkpoint_do_not_farm_score() {
        let mut g = Game::new(8);
        g.x = (0..WIDTH).find(|&x| g.occupied(x, HEIGHT-2, 0)).unwrap();
        g.step(Move::Up);
        assert_eq!((g.y, g.lives, g.score), (HEIGHT-1, 2, 0));
        g.y = RELAY;
        g.step(Move::Wait);
        assert!(g.checkpoint);
        let score = g.score;
        g.x = (0..WIDTH).find(|&x| g.occupied(x, RELAY-1, g.tick)).unwrap();
        g.step(Move::Up);
        assert_eq!((g.y, g.lives, g.score), (RELAY, 1, score));
        g.x = (0..WIDTH).find(|&x| g.occupied(x, RELAY-1, g.tick)).unwrap();
        g.step(Move::Up);
        assert_eq!(g.phase, Phase::Lost);
        let tick = g.tick; g.step(Move::Wait); assert_eq!(g.tick, tick);
    }
    #[test]
    fn moving_traffic_can_collide_with_stationary_packet() {
        let mut g = Game::new(9);
        let (x, t) = (0..100).find_map(|t| (0..WIDTH).find(|&x|
            !g.occupied(x, 1, t) && g.occupied(x, 1, t + 1)).map(|x| (x, t))).unwrap();
        g.x = x; g.y = 1; g.tick = t;
        g.step(Move::Wait);
        assert_eq!(g.lives, 2);
    }
    #[test]
    fn gate_only_delivery_and_score() {
        let mut g = Game::new(5);
        g.x = if g.gate > 1 { 0 } else { WIDTH-1 }; g.y = 0;
        g.step(Move::Wait); assert_eq!(g.delivered, 0);
        g.x = g.gate;
        g.step(Move::Wait); assert_eq!((g.delivered, g.stage, g.y), (1, 2, HEIGHT-1));
        assert_eq!(g.score, 290);
    }
    #[test]
    fn bots_complete_original_campaigns_using_legal_moves() {
        for seed in 1..=8 {
            let mut g = Game::new(seed);
            let mut route = VecDeque::new();
            for _ in 0..4000 {
                if route.is_empty() { route = g.plan(); }
                let action = route.pop_front().unwrap();
                g.step(action);
                if matches!(g.event, Event::Collision | Event::Delivery) { route.clear(); }
                if g.phase != Phase::Playing { break; }
            }
            assert_eq!(g.phase, Phase::Won, "seed={seed}, stage={}", g.stage);
            assert_eq!(g.delivered, STAGES);
            assert_eq!(g.lives, 3);
            assert_eq!(g.score, 12*140 + 12*100 + 50*(12*13/2));
        }
    }
}
