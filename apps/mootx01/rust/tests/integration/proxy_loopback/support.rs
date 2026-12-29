use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use tempfile::TempDir;

pub(crate) const REQUEST: &str = r#"{"jsonrpc":"2.0","id":42,"method":"tools/call","params":{}}"#;
pub(crate) const VALID_BODY: &[u8] = br#"{"jsonrpc":"2.0","id":42,"result":{}}"#;

const DEADLINE: Duration = Duration::from_secs(60);

pub(crate) fn silent_listener() -> (u16, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = [0u8; 1024];
        let _ = s.read(&mut buf);
        let _ = s.read(&mut buf);
    });
    (port, handle)
}

pub(crate) fn http_resp(status: u16, reason: &str, body: &[u8]) -> Vec<u8> {
    let mut r = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    r.extend_from_slice(body);
    r
}

pub(crate) fn http_resp_garbage_status(body: &[u8]) -> Vec<u8> {
    let mut r = format!("GARBAGE LINE\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len())
        .into_bytes();
    r.extend_from_slice(body);
    r
}

pub(crate) fn stub_server(responses: Vec<Vec<u8>>) -> (u16, JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        for resp in responses {
            if let Ok((mut conn, _)) = listener.accept() {
                let mut drain = vec![0u8; 8192];
                let _ = conn.read(&mut drain);
                let _ = conn.write_all(&resp);
            }
        }
    });
    (port, handle)
}

pub(crate) struct Proxy {
    child: Child,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
    reader: Option<JoinHandle<()>>,
    stderr: PathBuf,
    _root: TempDir,
}

pub(crate) fn spawn_proxy(port: u16) -> Proxy {
    let root = TempDir::new().unwrap();
    let stderr = root.path().join("stderr");
    let mut command = Command::new(env!("CARGO_BIN_EXE_mootx01"));
    command
        .args(["proxy", "--daemon-url", &format!("http://127.0.0.1:{port}")])
        .env("HOME", root.path().join("home"))
        .env("XDG_DATA_HOME", root.path().join("data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::from(File::create(&stderr).unwrap()));
    for (key, _) in std::env::vars_os() {
        if key.to_string_lossy().starts_with("MOOTX01_") {
            command.env_remove(key);
        }
    }
    let mut child = command.spawn().expect("spawn mootx01 proxy");
    let stdin = child.stdin.take();
    let stdout = child.stdout.take().unwrap();
    let (send, lines) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if !line.is_empty() && send.send(line).is_err() {
                return;
            }
        }
    });
    Proxy { child, stdin, lines, reader: Some(reader), stderr, _root: root }
}

impl Proxy {
    pub(crate) fn send(&mut self, frame: &str) {
        let stdin = self.stdin.as_mut().expect("stdin is open");
        writeln!(stdin, "{frame}").unwrap();
        stdin.flush().unwrap();
    }

    pub(crate) fn next_frame(&self) -> String {
        self.lines.recv_timeout(DEADLINE).expect("mootx01 proxy wrote no stdout frame within 60 seconds")
    }

    pub(crate) fn finish(mut self) -> (Vec<String>, String) {
        drop(self.stdin.take());
        let deadline = Instant::now() + DEADLINE;
        while self.child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < deadline, "mootx01 proxy did not exit within 60 seconds of stdin closing");
            std::thread::sleep(Duration::from_millis(20));
        }
        self.reader.take().unwrap().join().unwrap();
        (self.lines.try_iter().collect(), fs::read_to_string(&self.stderr).unwrap())
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
