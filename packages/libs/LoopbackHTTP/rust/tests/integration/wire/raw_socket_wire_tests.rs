use loopback_http::{HTTPRequest, HTTPReadOutcome, HTTPResponse, POSIXSocket, SSEStream};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::thread;

#[test]
fn raw_socket_request_outcomes_section_7() {
    let rows: &[(&str, &[u8], usize, usize, HTTPReadOutcome)] = &[
        ("get", b"GET /items?limit=2 HTTP/1.1\r\nX-Name: value\r\n\r\n", 1024, 1024,
         HTTPReadOutcome::Request(HTTPRequest { method: "GET".into(), path: "/items".into(), query: "limit=2".into(), headers: HashMap::from([("x-name".into(), "value".into())]), body: vec![], content_length: 0 })),
        ("post", b"POST /items HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello", 1024, 1024,
         HTTPReadOutcome::Request(HTTPRequest { method: "POST".into(), path: "/items".into(), query: "".into(), headers: HashMap::from([("content-length".into(), "5".into())]), body: b"hello".to_vec(), content_length: 5 })),
        ("truncated", b"POST /items HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello", 1024, 3,
         HTTPReadOutcome::Request(HTTPRequest { method: "POST".into(), path: "/items".into(), query: "".into(), headers: HashMap::from([("content-length".into(), "5".into())]), body: b"hel".to_vec(), content_length: 5 })),
        ("bare lf", b"GET / HTTP/1.1\nX: y\r\n\r\n", 1024, 1024, HTTPReadOutcome::Refused { status: 400 }),
        ("obs fold", b"GET / HTTP/1.1\r\n X: y\r\n\r\n", 1024, 1024, HTTPReadOutcome::Refused { status: 400 }),
        ("non-token", b"GET / HTTP/1.1\r\nBad Name: y\r\n\r\n", 1024, 1024, HTTPReadOutcome::Refused { status: 400 }),
        ("invalid length", b"POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n", 1024, 1024, HTTPReadOutcome::Refused { status: 400 }),
        ("differing lengths", b"POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 2\r\n\r\n", 1024, 1024, HTTPReadOutcome::Refused { status: 400 }),
        ("header cap", b"GET / HTTP/1.1\r\nX: long\r\n\r\n", 16, 1024, HTTPReadOutcome::Closed),
        ("eof before terminator", b"GET / HTTP/1.1\r\nX: y\r\n", 1024, 1024, HTTPReadOutcome::Closed),
    ];
    for (name, bytes, header_cap, body_cap, expected) in rows {
        let (fd, port) = POSIXSocket::listen_loopback_tcp(0).unwrap();
        // SAFETY: listen_loopback_tcp returns an owned listener descriptor.
        let listener = unsafe { TcpListener::from_raw_fd(fd) };
        let (header_cap, body_cap) = (*header_cap, *body_cap);
        let server = thread::spawn(move || {
            // SAFETY: accept_one returns an owned descriptor.
            let accepted = unsafe { OwnedFd::from_raw_fd(POSIXSocket::accept_one(listener.as_raw_fd()).unwrap()) };
            HTTPRequest::read_outcome(accepted.as_raw_fd(), header_cap, body_cap)
        });
        let mut client = TcpStream::connect(std::net::SocketAddr::from(([127, 0, 0, 1], port))).unwrap();
        client.write_all(bytes).unwrap();
        client.shutdown(Shutdown::Write).unwrap();
        assert_eq!(&server.join().unwrap(), expected, "{name}");
    }
}

#[test]
fn raw_socket_response_bytes_section_5() {
    let rows: &[(&str, &[u8])] = &[
        ("response", b"HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nContent-Length: 2\r\nA-First: one\r\nZ-Last: two\r\nConnection: close\r\n\r\nhi"),
        ("sse", b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\ndata: a\ndata: b\n\n: ping\n\n"),
    ];
    for (name, expected) in rows {
        let (fd, port) = POSIXSocket::listen_loopback_tcp(0).unwrap();
        // SAFETY: listen_loopback_tcp returns an owned listener descriptor.
        let listener = unsafe { TcpListener::from_raw_fd(fd) };
        let is_sse = *name == "sse";
        let server = thread::spawn(move || {
            // SAFETY: accept_one returns an owned descriptor.
            let accepted = unsafe { OwnedFd::from_raw_fd(POSIXSocket::accept_one(listener.as_raw_fd()).unwrap()) };
            if is_sse {
                let stream = SSEStream::new(accepted.as_raw_fd());
                assert!(stream.write_head());
                assert!(stream.send("a\r\nb"));
                assert!(stream.send_comment("ping"));
            } else {
                HTTPResponse::new(201, HashMap::from([
                    ("Content-Type".into(), "text/plain".into()),
                    ("content-length".into(), "999".into()),
                    ("Z-Last".into(), "two".into()),
                    ("A-First".into(), "one".into()),
                ]), b"hi".to_vec()).send(accepted.as_raw_fd());
            }
        });
        let mut client = TcpStream::connect(std::net::SocketAddr::from(([127, 0, 0, 1], port))).unwrap();
        let mut bytes = Vec::new();
        client.read_to_end(&mut bytes).unwrap();
        server.join().unwrap();
        assert_eq!(bytes.as_slice(), *expected, "{name}");
    }
}
