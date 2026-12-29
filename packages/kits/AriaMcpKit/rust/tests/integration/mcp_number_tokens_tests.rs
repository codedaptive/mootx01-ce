// codechi:test zit
//! The HTTP transport half of the shared vector
//! `Tests/Conformance/mcp_number_tokens_v1.json`: integration, because it binds
//! a loopback port, exchanges bytes over the socket and serves the in-memory
//! default estate. The server echoes a double JSON-RPC id through its own reply
//! writer, which must write the vector's token, as Swift's does. The vector's
//! other checks, and the stdio twin, are in the unit program
//! (`tests/mcp_number_tokens_tests.rs`).
use std::io::{Read, Write};
use std::net::TcpStream;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::http_server::{bind_loopback, serve_once};
use aria_mcp::server::ServerConfig;

use crate::double_ids::DOUBLE_IDS;
use crate::ping::ping;

#[test]
fn the_http_server_writes_a_double_as_swift_does() {
    let config = ServerConfig::default_inmemory();
    let dispatcher = Dispatcher::new(config.registry, &config.server_name, &config.server_version, &config.build_serial, None);
    for (id, wire) in DOUBLE_IDS {
        let listener = bind_loopback(0).expect("bind loopback");
        let port = listener.local_addr().unwrap().port();
        let body = ping(id);
        // Connect and send first: the handshake completes in the listen
        // backlog, so one thread can send, serve, then read.
        let mut client = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        write!(client, "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        client.flush().unwrap();
        serve_once(&listener, &dispatcher, 4 * 1024 * 1024, None);
        let mut reply = String::new();
        client.read_to_string(&mut reply).unwrap();
        assert!(reply.contains(&format!(r#""id":{wire},"#)), "{id}: {reply}");
    }
}
