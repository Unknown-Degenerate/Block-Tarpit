//! Bounded input and output shared by every built-in terminal game.
use std::io::{self, BufRead, IsTerminal, Write};
use std::sync::mpsc::{self, SyncSender, Receiver};
use std::thread;
use std::time::Duration;

// A bounded asynchronous writer prevents an unresponsive SSH client from blocking
// the game or accumulating unbounded output; a full queue ends the session.
pub(crate) struct FrameWriter {
    pub(crate) tx: SyncSender<Vec<u8>>,
    pub(crate) buf: Vec<u8>,
}
impl Write for FrameWriter {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.buf.len().saturating_add(bytes.len()) > 8192 {
            return Err(io::Error::other("frame exceeds limit"));
        }
        self.buf.extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        if self.buf.is_empty() { return Ok(()); }
        self.tx.try_send(std::mem::take(&mut self.buf))
            .map_err(|_| io::Error::new(io::ErrorKind::BrokenPipe, "client output unavailable"))
    }
}


pub(crate) fn run_with_io<F>(game: F) -> io::Result<()>
where F: FnOnce(&mut FrameWriter, Receiver<u8>, bool) -> io::Result<()> {
    let (tx, rx) = mpsc::sync_channel::<u8>(64);
    thread::spawn(move || {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        loop {
            let bytes = match input.fill_buf() { Ok(b) if !b.is_empty() => b, _ => break };
            let len = bytes.len();
            for &b in bytes {
                if tx.send(b).is_err() { return; }
            }
            input.consume(len);
        }
    });
    let interactive = io::stdout().is_terminal();
    let (frame_tx, frame_rx) = mpsc::sync_channel::<Vec<u8>>(4);
    let (done_tx, done_rx) = mpsc::channel();
    thread::spawn(move || {
        let stdout = io::stdout();
        let mut out = stdout.lock();
        for frame in frame_rx {
            if out.write_all(&frame).and_then(|_| out.flush()).is_err() { break; }
        }
        let _ = done_tx.send(());
    });
    let mut writer = FrameWriter { tx: frame_tx, buf: Vec::new() };
    let result = game(&mut writer, rx, interactive);
    drop(writer);
    // A blocked output thread cannot prolong the session indefinitely.
    let _ = done_rx.recv_timeout(Duration::from_secs(2));
    result
}
