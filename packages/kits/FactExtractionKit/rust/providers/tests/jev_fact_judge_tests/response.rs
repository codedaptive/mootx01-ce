// codechi:test zit
use fact_extraction_kit_providers::jev_fact_judge::*;

#[test]
fn the_response_reader_takes_a_whole_answer_and_refuses_everything_else() {
    let read = |bytes: &[u8]| read_http_response(&mut &bytes[..]);
    let body = br#"{"answers":{"stated":{"noul":0.8}}}"#;
    let whole = [format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes(), body].concat();
    assert_eq!(read(&whole).unwrap(), JevHttpResponse { status: 200, body: body.to_vec() });
    assert_eq!(jev_p_true(&read(&whole).unwrap()), Ok(0.8));
    // No length: the body runs to the close.
    assert_eq!(read(b"HTTP/1.0 429 Too Many Requests\r\n\r\n").unwrap().status, 429);
    // A redirect is read, not followed, and is refused by the answer reader.
    let redirect = read(b"HTTP/1.1 301 Moved\r\nLocation: https://elsewhere.example/\r\nContent-Length: 0\r\n\r\n").unwrap();
    assert_eq!(jev_p_true(&redirect), Err(JevJudgeFailure::Redirect));
    // A chunked body, a disagreeing or doubled length, a bad status line, no header end.
    assert_eq!(read(b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n"), Err(JevJudgeFailure::Malformed));
    assert_eq!(read(b"HTTP/1.1 200 OK\r\nContent-Length: 9\r\n\r\nshort"), Err(JevJudgeFailure::Malformed));
    assert_eq!(read(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\nhello"), Err(JevJudgeFailure::Malformed));
    assert_eq!(read(b"SPDY/3 200 OK\r\n\r\n"), Err(JevJudgeFailure::Malformed));
    assert_eq!(read(b"HTTP/1.1 2000 OK\r\n\r\n"), Err(JevJudgeFailure::Malformed));
    assert_eq!(read(b"HTTP/1.1 200 OK\r\nContent-Length: 0"), Err(JevJudgeFailure::Malformed));
    // A body past the cap is refused.
    let oversized = [b"HTTP/1.1 200 OK\r\n\r\n".as_slice(), &vec![b'x'; JEV_MAXIMUM_RESPONSE_BYTES + 1]].concat();
    assert_eq!(read(&oversized), Err(JevJudgeFailure::Oversized));
    // A head that never ends is refused once past its cap; a body with no length that never ends, past both caps.
    let endless = vec![b'x'; JEV_MAXIMUM_HEADER_BYTES + JEV_MAXIMUM_RESPONSE_BYTES + 10_000];
    assert_eq!(read(&endless), Err(JevJudgeFailure::Malformed));
    let endless_body = [b"HTTP/1.1 200 OK\r\n\r\n".as_slice(), &endless].concat();
    assert_eq!(read(&endless_body), Err(JevJudgeFailure::Oversized));
    // A declared length past the cap is refused before the body is read.
    assert_eq!(read(b"HTTP/1.1 200 OK\r\nContent-Length: 70000\r\n\r\n"), Err(JevJudgeFailure::Oversized));
}

/// Gives `bytes`, then fails every later read, as a TLS stream closed without
/// a close notice does on some platforms.
struct ThenFails { bytes: Vec<u8>, at: usize }
impl std::io::Read for ThenFails {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.at >= self.bytes.len() { return Err(std::io::Error::from(std::io::ErrorKind::ConnectionReset)); }
        let count = buffer.len().min(self.bytes.len() - self.at).min(7);
        buffer[..count].copy_from_slice(&self.bytes[self.at..self.at + count]);
        self.at += count;
        Ok(count)
    }
}

#[test]
fn reading_stops_once_the_declared_body_arrived_so_a_later_read_error_is_never_seen() {
    let body = br#"{"answers":{"stated":{"noul":0.8}}}"#;
    let whole = [format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes(), body].concat();
    let mut reader = ThenFails { bytes: whole, at: 0 };
    assert_eq!(read_http_response(&mut reader).unwrap(), JevHttpResponse { status: 200, body: body.to_vec() });
    // Without a length the body runs to the close, so an error before it is a failure.
    let mut open_ended = ThenFails { bytes: b"HTTP/1.1 200 OK\r\n\r\n{}".to_vec(), at: 0 };
    assert_eq!(read_http_response(&mut open_ended), Err(JevJudgeFailure::Offline));
}

/// A loopback peer that sends `first` and then one byte every 50 ms for at most
/// two seconds. Loopback only; no network.
fn trickling_peer(first: &'static [u8]) -> std::net::SocketAddr {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    std::thread::spawn(move || {
        if let Some(Ok(mut peer)) = listener.incoming().next() {
            use std::io::Write;
            let _ = peer.write_all(first);
            let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
            while std::time::Instant::now() < until && peer.write_all(b"\x01").is_ok() {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
    });
    address
}

/// The answer: a peer that trickles bytes and never closes is cut off at the
/// deadline, though each read returns far inside its own timeout.
#[test]
fn a_peer_that_trickles_the_answer_is_cut_off_at_the_deadline() {
    let bound = std::time::Duration::from_millis(400);
    let started = std::time::Instant::now();
    let tcp = std::net::TcpStream::connect(trickling_peer(b"")).unwrap();
    let mut stream = JevDeadlineStream::new(tcp, std::time::Instant::now() + bound);
    assert_eq!(read_http_response(&mut stream), Err(JevJudgeFailure::Timeout));
    assert!(started.elapsed() < bound * 3, "cut off near the deadline: {:?}", started.elapsed());
}

/// The TLS handshake: the peer opens a valid 16 KiB handshake
/// record header, then trickles its body one byte every 50 ms, so every read
/// the TLS library makes returns well inside a 10 s step timeout. Only a
/// deadline enforced on every read stops it near the bound; a timeout set once
/// on the socket waits until the peer stops (2 s here, past the 1.2 s gate;
/// about 800 s for the whole record).
#[test]
fn a_peer_that_trickles_the_tls_handshake_is_cut_off_at_the_deadline() {
    let bound = std::time::Duration::from_millis(400);
    let started = std::time::Instant::now();
    let tcp = std::net::TcpStream::connect(trickling_peer(&[0x16, 0x03, 0x03, 0x40, 0x00])).unwrap();
    let connector = native_tls::TlsConnector::new().unwrap();
    assert!(connector.connect(JEV_HOST, JevDeadlineStream::new(tcp, std::time::Instant::now() + bound)).is_err());
    assert!(started.elapsed() < bound * 3, "handshake cut off near the deadline: {:?}", started.elapsed());
}
