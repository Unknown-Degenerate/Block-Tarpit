use std::io::{self, BufRead, Write};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const WIDTH: usize = 9;
const HEIGHT: usize = 16;
const MAX_SESSION: Duration = Duration::from_secs(180);
const TICK: Duration = Duration::from_millis(850);
type Cell = (i32, i32);

// Original mix of falling shapes: dominoes, corners, bars and a square.
const SHAPES: &[&[Cell]] = &[
    &[(0, 0), (1, 0)],
    &[(0, 0), (0, 1), (1, 1)],
    &[(0, 0), (1, 0), (2, 0)],
    &[(0, 0), (1, 0), (0, 1), (1, 1)],
    &[(0, 0), (0, 1), (0, 2), (1, 2)],
    &[(0, 0), (1, 0), (2, 0), (1, 1)],
];

#[derive(Clone)]
struct Piece {
    x: i32,
    y: i32,
    cells: Vec<Cell>,
}
struct Game {
    board: [[bool; WIDTH]; HEIGHT],
    active: Piece,
    state: u64,
    rows: u32,
    placed: u32,
    dead: bool,
}
impl Game {
    fn new(seed: u64) -> Self {
        let mut game = Self {
            board: [[false; WIDTH]; HEIGHT],
            active: Piece { x: 0, y: 0, cells: vec![] },
            state: seed.max(1),
            rows: 0,
            placed: 0,
            dead: false,
        };
        game.spawn();
        game
    }
    fn next(&mut self) -> usize {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        (x % SHAPES.len() as u64) as usize
    }
    fn spawn(&mut self) {
        let i = self.next();
        self.active = Piece { x: (WIDTH / 2 - 1) as i32, y: 0, cells: SHAPES[i].to_vec() };
        self.dead = !self.fits(&self.active);
    }
    fn fits(&self, p: &Piece) -> bool {
        p.cells.iter().all(|&(dx,dy)| {
            let (x,y) = (p.x + dx, p.y + dy);
            x >= 0 && y >= 0 && x < WIDTH as i32 && y < HEIGHT as i32
                && !self.board[y as usize][x as usize]
        })
    }
    fn shift(&mut self, dx: i32, dy: i32) -> bool {
        let mut p = self.active.clone();
        p.x += dx;
        p.y += dy;
        if self.fits(&p) { self.active = p; true } else { false }
    }
    fn rotate(&mut self) {
        let mut p = self.active.clone();
        p.cells = p.cells.iter().map(|&(x,y)| (-y,x)).collect();
        let min_x = p.cells.iter().map(|c| c.0).min().unwrap_or(0);
        let min_y = p.cells.iter().map(|c| c.1).min().unwrap_or(0);
        for c in &mut p.cells { c.0 -= min_x; c.1 -= min_y; }
        for kick in [0,-1,1,-2,2] {
            let mut candidate = p.clone();
            candidate.x += kick;
            if self.fits(&candidate) { self.active = candidate; break; }
        }
    }
    fn clear_rows(&mut self) {
        let mut new = [[false; WIDTH]; HEIGHT];
        let mut dst = HEIGHT;
        for row in self.board.iter().rev() {
            if row.iter().all(|&v| v) {
                self.rows += 1;
            } else {
                dst -= 1;
                new[dst] = *row;
            }
        }
        self.board = new;
    }
    fn lock(&mut self) {
        if self.dead || !self.fits(&self.active) { self.dead = true; return; }
        for &(dx,dy) in &self.active.cells {
            self.board[(self.active.y+dy) as usize][(self.active.x+dx) as usize] = true;
        }
        self.placed += 1;
        self.clear_rows();
        self.spawn();
    }
    fn step(&mut self) {
        if !self.dead && !self.shift(0,1) { self.lock(); }
    }
    fn drop_piece(&mut self) {
        if self.dead { return; }
        while self.shift(0,1) {}
        self.lock();
    }
    fn render(&self, out: &mut impl Write, secs: u64) -> io::Result<()> {
        // Fixed, machine-readable frame. No client-controlled text is printed.
        writeln!(out, "\r\n[ ACCESS VERIFICATION | rows={} | pieces={} | remaining={}s ]", self.rows,self.placed,secs)?;
        writeln!(out, "+{}+", "-".repeat(WIDTH))?;
        for y in 0..HEIGHT {
            let mut row = String::with_capacity(WIDTH);
            for x in 0..WIDTH {
                let falling = !self.dead && self.active.cells.iter().any(|&(dx,dy)|
                    (self.active.x+dx,self.active.y+dy)==(x as i32,y as i32));
                row.push(if falling {'@'} else if self.board[y][x] {'#'} else {'.'});
            }
            writeln!(out, "|{}|",row)?;
        }
        writeln!(out, "+{}+\nA left | D right | W rotate | S down | X drop | Q disconnect", "-".repeat(WIDTH))?;
        out.flush()
    }
}

#[derive(Clone, Copy)]
enum End { GameOver, Timeout, Disconnect, Quit }
impl End {
    fn as_str(self) -> &'static str {
        match self {
            Self::GameOver => "GAME OVER",
            Self::Timeout => "SESSION EXPIRED",
            Self::Disconnect => "CLIENT DISCONNECTED",
            Self::Quit => "SESSION CLOSED",
        }
    }
}
fn run(out: &mut impl Write, input: mpsc::Receiver<u8>, seed: u64) -> io::Result<()> {
    writeln!(out, "[ ACCESS CONTROL ]\nInteractive verification required.\nComplete the security challenge to request shell access.\n")?;
    let start = Instant::now();
    let deadline = start + MAX_SESSION;
    let mut game = Game::new(seed);
    let mut next_tick = start + TICK;
    game.render(out, MAX_SESSION.as_secs())?;
    let end = loop {
        let now = Instant::now();
        if now >= deadline { break End::Timeout; }
        if game.dead { break End::GameOver; }
        // Time-based gravity is independent of input rate, even if input is flooded.
        if now >= next_tick {
            game.step();
            next_tick = now + TICK;
            game.render(out,deadline.saturating_duration_since(now).as_secs())?;
            continue;
        }
        let wait = next_tick.min(deadline).saturating_duration_since(now);
        match input.recv_timeout(wait) {
            Ok(b'a' | b'A') => { game.shift(-1,0); }
            Ok(b'd' | b'D') => { game.shift(1,0); }
            Ok(b'w' | b'W') => game.rotate(),
            Ok(b's' | b'S') => game.step(),
            Ok(b'x' | b'X') => game.drop_piece(),
            Ok(b'q' | b'Q') => break End::Quit,
            Ok(_) => continue,
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => break End::Disconnect,
        }
        // Fixed-rate rendering limits output amplification by rapid commands.
    };
    writeln!(out, "\n{}\nACCESS DENIED\nRows cleared: {} | Pieces placed: {} | Elapsed: {}s",
        end.as_str(),game.rows,game.placed,start.elapsed().as_secs())?;
    out.flush()
}
fn main() -> io::Result<()> {
    // Small bounded channel prevents an input flood consuming unbounded memory.
    let (tx, rx) = mpsc::sync_channel::<u8>(64);
    thread::spawn(move || {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        loop {
            // Read bounded chunks, not unbounded lines.
            let bytes = match input.fill_buf() { Ok(b) if !b.is_empty() => b, _ => break };
            let len = bytes.len();
            for &b in bytes {
                if tx.send(b).is_err() { return; }
            }
            input.consume(len);
        }
    });
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos() as u64;
    run(&mut io::stdout().lock(),rx,seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn row_clear_moves_remaining_cells_down() {
        let mut g = Game::new(12);
        g.board[HEIGHT-1] = [true;WIDTH];
        g.board[HEIGHT-2][3] = true;
        g.clear_rows();
        assert_eq!(g.rows,1);
        assert!(g.board[HEIGHT-1][3]);
        assert!(!g.board[HEIGHT-2][3]);
    }
    #[test]
    fn no_off_board_movement() {
        let mut g = Game::new(12);
        while g.shift(-1,0) {}
        assert!(!g.shift(-1,0));
        assert!(g.fits(&g.active));
    }
    #[test]
    fn drops_until_game_over() {
        let mut g = Game::new(12);
        for _ in 0..100 { if g.dead { break; } g.drop_piece(); }
        assert!(g.dead);
    }
    #[test]
    fn unchanged_seed_same_sequence() {
        let mut a=Game::new(123);
        let mut b=Game::new(123);
        for _ in 0..25 { assert_eq!(a.next(),b.next()); }
    }
    #[test]
    fn quit_never_grants_shell_access() {
        let (tx,rx)=mpsc::channel();
        tx.send(b'q').unwrap();
        let mut out=Vec::new();
        run(&mut out,rx,42).unwrap();
        let s=String::from_utf8(out).unwrap();
        assert!(s.contains("Interactive verification required"));
        assert!(s.contains("ACCESS DENIED"));
    }
}
