//! A live SCRAM client and small-window sockets for the write deadline test
//! (manager_lane_write_deadline.rs). Unsafe socket calls set the receive
//! buffer before connect, so a large reply cannot drain.

use hmac::{Hmac, KeyInit, Mac};
use mootx01_cli::community::manager_lane::{make_verifier, ManagerLaneGate};
use sha2_0_11::{Digest, Sha256};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd};
use std::time::{Duration, Instant};

const NONCE: &str = "AQEBAQEBAQEBAQEBAQEBAQEB";

fn hmac(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).unwrap();
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    for chunk in bytes.chunks(3) {
        let bits = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        result.push(char::from(ALPHABET[((bits >> 18) & 63) as usize]));
        result.push(char::from(ALPHABET[((bits >> 12) & 63) as usize]));
        result.push(if chunk.len() > 1 { char::from(ALPHABET[((bits >> 6) & 63) as usize]) } else { '=' });
        result.push(if chunk.len() > 2 { char::from(ALPHABET[(bits & 63) as usize]) } else { '=' });
    }
    result
}

pub(crate) fn session_token(gate: &ManagerLaneGate) -> String {
    let password = "manager-password-for-integration-test";
    let salt = [7u8; 16];
    let verifier = make_verifier(password, &salt, 1).unwrap();
    let code = gate.open_setup_window().unwrap();
    gate.set_verifier(Some(&code), &salt, 1, &verifier.stored_key, &verifier.server_key).unwrap();
    let first = gate.start_exchange(&format!("n,,n=,r={NONCE}")).unwrap();
    let nonce = first.server_first.split(',').next().unwrap().strip_prefix("r=").unwrap();
    let without_proof = format!("c=biws,r={nonce}");
    let auth = format!("n=,r={NONCE},{},{without_proof}", first.server_first);
    // PBKDF2-HMAC-SHA256 with one iteration is U1 = HMAC(password, salt || INT(1)).
    let salted = hmac(password.as_bytes(), &[salt.as_slice(), &[0, 0, 0, 1]].concat());
    let client_key = hmac(&salted, b"Client Key");
    let stored_key = Sha256::digest(&client_key);
    let signature = hmac(&stored_key, auth.as_bytes());
    let proof: Vec<u8> = client_key.iter().zip(signature).map(|(a, b)| a ^ b).collect();
    gate.finish_exchange(&first.exchange, &format!("{without_proof},p={}", base64(&proof))).unwrap().token
}

pub(crate) fn small_window_connection(port: u16) -> TcpStream {
    // SAFETY: the new descriptor is owned by TcpStream; all pointers refer to
    // initialized, correctly sized values for the duration of each syscall.
    unsafe {
        let fd = libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0);
        assert!(fd >= 0, "socket: {}", std::io::Error::last_os_error());
        let stream = TcpStream::from_raw_fd(fd);
        let size: libc::c_int = 4096;
        assert_eq!(libc::setsockopt(stream.as_raw_fd(), libc::SOL_SOCKET, libc::SO_RCVBUF,
            (&size as *const libc::c_int).cast(), std::mem::size_of_val(&size).try_into().unwrap()), 0);
        let mut addr: libc::sockaddr_in = std::mem::zeroed();
        #[cfg(any(target_os = "macos", target_os = "ios", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd"))]
        { addr.sin_len = std::mem::size_of_val(&addr).try_into().unwrap(); }
        addr.sin_family = libc::AF_INET.try_into().unwrap();
        addr.sin_port = port.to_be();
        addr.sin_addr.s_addr = u32::from_ne_bytes([127, 0, 0, 1]);
        assert_eq!(libc::connect(stream.as_raw_fd(), (&addr as *const libc::sockaddr_in).cast(),
            std::mem::size_of_val(&addr).try_into().unwrap()), 0, "connect: {}", std::io::Error::last_os_error());
        stream
    }
}

/// Waits until all 16 slots are free, so no stalled connection is still being written.
/// Each try opens 16 idle connections, then a probe; the probe's 503 means the lane has
/// decided every idle connection, so an empty answer marks an admitted one and a 503 a
/// refused one. True once all 16 are admitted; false after 60 seconds.
pub(crate) fn wait_for_all_slots(port: u16) -> bool {
    let guard = Instant::now() + Duration::from_secs(60);
    while Instant::now() < guard {
        let mut idle: Vec<_> = (0..16).map(|_| TcpStream::connect(("127.0.0.1", port)).unwrap()).collect();
        if probe(port).starts_with("HTTP/1.1 503 ") {
            let mut admitted = 0;
            for stream in &mut idle {
                stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let _ = stream.shutdown(Shutdown::Write);
                let mut response = Vec::new();
                if let Err(error) = stream.read_to_end(&mut response) {
                    assert!(matches!(error.kind(), std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::ConnectionAborted | std::io::ErrorKind::BrokenPipe),
                        "idle connection did not close: {error}");
                }
                if response.is_empty() { admitted += 1; }
                else { assert!(response.starts_with(b"HTTP/1.1 503 ")); }
            }
            if admitted == 16 { return true; }
        }
        drop(idle);
        std::thread::sleep(Duration::from_millis(100));
    }
    false
}

pub(crate) fn probe(port: u16) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    stream.write_all(b"GET /api/lattice HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut bytes = Vec::new();
    // A busy answer closes without reading the request, which can reset TCP.
    let _ = stream.read_to_end(&mut bytes);
    String::from_utf8(bytes).unwrap()
}
