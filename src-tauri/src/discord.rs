//! Minimal client for Discord's local IPC (the documented Rich Presence transport).
//! Frame: u32 LE opcode, u32 LE payload length, JSON payload.

use serde_json::{json, Value};
use std::io::{self, Read, Write};

trait Pipe: Read + Write + Send {}
impl<T: Read + Write + Send> Pipe for T {}

pub struct Discord {
    client_id: String,
    conn: Option<Box<dyn Pipe>>,
    nonce: u64,
}

impl Discord {
    pub fn new(client_id: &str) -> Self {
        Self { client_id: client_id.to_string(), conn: None, nonce: 0 }
    }

    pub fn connected(&self) -> bool {
        self.conn.is_some()
    }

    /// Sets (Some) or clears (None) the activity. Reconnects when needed.
    pub fn set_activity(&mut self, activity: Option<Value>) -> io::Result<()> {
        if self.client_id.is_empty() {
            return Err(io::Error::new(io::ErrorKind::NotFound, "no Discord client id"));
        }
        if self.conn.is_none() {
            self.connect()?;
        }
        self.nonce += 1;
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "args": { "pid": std::process::id(), "activity": activity },
            "nonce": self.nonce.to_string(),
        });
        let result = self.send(1, &payload).and_then(|_| self.recv());
        if result.is_err() {
            self.conn = None;
        }
        result.map(|_| ())
    }

    fn connect(&mut self) -> io::Result<()> {
        let mut last = io::Error::new(io::ErrorKind::NotFound, "Discord not running");
        for i in 0..10 {
            match open_pipe(i) {
                Ok(pipe) => {
                    self.conn = Some(pipe);
                    let hello = json!({ "v": 1, "client_id": self.client_id });
                    match self.send(0, &hello).and_then(|_| self.recv()) {
                        Ok(_) => return Ok(()),
                        Err(e) => {
                            self.conn = None;
                            last = e;
                        }
                    }
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn send(&mut self, op: u32, payload: &Value) -> io::Result<()> {
        let conn = self.conn.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        let body = payload.to_string().into_bytes();
        let mut frame = Vec::with_capacity(8 + body.len());
        frame.extend_from_slice(&op.to_le_bytes());
        frame.extend_from_slice(&(body.len() as u32).to_le_bytes());
        frame.extend_from_slice(&body);
        conn.write_all(&frame)?;
        conn.flush()
    }

    fn recv(&mut self) -> io::Result<Value> {
        let conn = self.conn.as_mut().ok_or(io::ErrorKind::NotConnected)?;
        let mut header = [0u8; 8];
        conn.read_exact(&mut header)?;
        let op = u32::from_le_bytes(header[0..4].try_into().unwrap());
        let len = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
        if len > 1 << 20 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "frame too large"));
        }
        let mut body = vec![0u8; len];
        conn.read_exact(&mut body)?;
        let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        // Opcode 2 = close; an "ERROR" event means Discord rejected the call.
        if op == 2 || value.get("evt").and_then(Value::as_str) == Some("ERROR") {
            return Err(io::Error::new(io::ErrorKind::Other, value.to_string()));
        }
        Ok(value)
    }
}

#[cfg(unix)]
fn open_pipe(i: u32) -> io::Result<Box<dyn Pipe>> {
    use std::os::unix::net::UnixStream;
    let mut dirs: Vec<String> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .iter()
        .filter_map(|k| std::env::var(k).ok())
        .collect();
    dirs.push("/tmp".into());
    let mut last = io::Error::new(io::ErrorKind::NotFound, "no socket");
    for dir in dirs {
        let path = format!("{}/discord-ipc-{i}", dir.trim_end_matches('/'));
        match UnixStream::connect(&path) {
            Ok(s) => {
                s.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
                return Ok(Box::new(s));
            }
            Err(e) => last = e,
        }
    }
    Err(last)
}

#[cfg(windows)]
fn open_pipe(i: u32) -> io::Result<Box<dyn Pipe>> {
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!(r"\\.\pipe\discord-ipc-{i}"))?;
    Ok(Box::new(f))
}
