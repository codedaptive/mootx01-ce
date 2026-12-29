use crate::aria_mcp_command::aria_mcp_command;
use crate::support::{Mootx01Env, Scratch};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::process::{Child, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub(crate) struct HeldServer {
    child: Child,
    stderr: Arc<Mutex<Vec<u8>>>,
}

impl HeldServer {
    pub(crate) fn spawn(scratch: &Scratch, arguments: &[&str], overrides: &[(&str, Option<&str>)]) -> Self {
        let mut child = aria_mcp_command(scratch, arguments, Mootx01Env::Cleared, overrides)
            .env("CFFIXED_USER_HOME", &scratch.0)
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .expect("spawn aria-mcp");
        let mut pipe = child.stderr.take().expect("piped stderr");
        let stderr = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&stderr);
        std::thread::spawn(move || {
            let mut bytes = [0; 4096];
            while let Ok(count) = pipe.read(&mut bytes) {
                if count == 0 { break; }
                sink.lock().expect("lock stderr").extend_from_slice(&bytes[..count]);
            }
        });
        Self { child, stderr }
    }

    pub(crate) fn is_running(&mut self) -> bool {
        self.child.try_wait().expect("poll aria-mcp").is_none()
    }

    pub(crate) fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.stderr.lock().expect("lock stderr")).into_owned()
    }

    pub(crate) fn post(&mut self, port: u16, body: &str) -> (u16, String) {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut stream = loop {
            match TcpStream::connect_timeout(&address, Duration::from_millis(250)) {
                Ok(stream) => break stream,
                Err(error) => {
                    assert!(self.is_running(), "aria-mcp exited before HTTP connect: {error}; stderr: {}", self.stderr());
                    assert!(Instant::now() < deadline, "aria-mcp HTTP connect timed out: {error}; stderr: {}", self.stderr());
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        };
        stream.set_read_timeout(Some(Duration::from_secs(30))).expect("set read timeout");
        stream.set_write_timeout(Some(Duration::from_secs(30))).expect("set write timeout");
        let request = format!(
            "POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).unwrap_or_else(|error| panic!("HTTP write failed: {error}; stderr: {}", self.stderr()));
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap_or_else(|error| panic!("HTTP read failed: {error}; stderr: {}", self.stderr()));
        let (headers, body) = response.split_once("\r\n\r\n").expect("HTTP response headers and body");
        let status = headers.lines().next().expect("HTTP status line")
            .split_whitespace().nth(1).expect("HTTP status code")
            .parse().expect("numeric HTTP status code");
        (status, body.to_owned())
    }
}

impl Drop for HeldServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
