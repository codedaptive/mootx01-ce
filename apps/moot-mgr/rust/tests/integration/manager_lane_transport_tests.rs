use std::io::{Read, Write};
use std::net::TcpListener;
use moot_mgr::manager_lane::{ManagerLaneHttpRequest, ManagerLaneTransport, ManagerLaneTransportError, TcpManagerLaneTransport};

#[test]
fn real_loopback_replies_enforce_sixteen_ki_b_boundary() {
    for kind in 0..3 {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let peer = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut byte = [0];
            while !request.ends_with(b"\r\n\r\n") {
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
            }
            let mut response = match kind {
                0 => b"HTTP/1.1 200 OK\r\nContent-Length: 16384\r\n\r\n".to_vec(),
                1 => b"HTTP/1.1 200 OK\r\nContent-Length: 16385\r\n\r\n".to_vec(),
                _ => b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4001\r\n".to_vec(),
            };
            if kind != 1 { response.extend_from_slice(&vec![b'a'; if kind == 0 { 16_384 } else { 16_385 }]); }
            if kind == 2 { response.extend_from_slice(b"\r\n0\r\n\r\n"); }
            if let Err(error) = stream.write_all(&response) {
                assert!(kind != 0 && matches!(error.kind(), std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::ConnectionReset));
            }
            String::from_utf8(request).unwrap()
        });
        let request = ManagerLaneHttpRequest { port, path: "/manager/auth/start".into(), headers: vec![], body: vec![] };
        let result = TcpManagerLaneTransport.send(&request);
        let wire = peer.join().unwrap();
        assert!(wire.starts_with("POST /manager/auth/start HTTP/1.1\r\n"));
        assert!(wire.to_ascii_lowercase().contains(&format!("host: 127.0.0.1:{port}\r\n")));
        assert!(!wire.to_ascii_lowercase().contains("\r\norigin:"));
        if kind == 0 {
            let response = result.unwrap();
            assert_eq!(response.status, 200);
            assert_eq!(response.body, vec![b'a'; 16_384]);
        } else {
            assert!(matches!(result, Err(ManagerLaneTransportError::TooLarge)));
        }
    }
}
