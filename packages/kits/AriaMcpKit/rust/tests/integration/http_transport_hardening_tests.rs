// codechi:test rit
//! Socket twin of the counters test in Swift's HTTPTransportHardeningTests+RoundTripCounters.swift.
//! This test reads GLOBAL_RPC_COUNTER, GLOBAL_LATENCY_NS_TOTAL and latency buckets.
//! They are process-global, and other tests serve HTTP, so it runs in a reexec child.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::Ordering;

use aria_mcp::http_server::{
    bind_loopback, test_seams::{serve_http, HttpGates},
    GLOBAL_LATENCY_FAST, GLOBAL_LATENCY_MID, GLOBAL_LATENCY_NS_TOTAL, GLOBAL_LATENCY_SLOW,
    GLOBAL_RPC_COUNTER,
};
use aria_mcp::server::ServerConfig;
use serving_lib::ConcurrencyGate;

#[test]
fn http_counters_increment_on_round_trip() {
    if crate::reexec::run_in_child() { return; }
    let rpc_before = GLOBAL_RPC_COUNTER.load(Ordering::Relaxed);
    let latency_before = GLOBAL_LATENCY_NS_TOTAL.load(Ordering::Relaxed);
    let buckets_before = GLOBAL_LATENCY_FAST.load(Ordering::Relaxed)
        + GLOBAL_LATENCY_MID.load(Ordering::Relaxed)
        + GLOBAL_LATENCY_SLOW.load(Ordering::Relaxed);
    let listener = bind_loopback(0).expect("bind loopback");
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).expect("connect");
    let body = r#"{"jsonrpc":"2.0","id":42,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#;
    let request = format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        body.len(), body
    );
    client.write_all(request.as_bytes()).unwrap();
    let gates = HttpGates {
        normal: ConcurrencyGate::new(4, 4),
        sse: ConcurrencyGate::new(2, 0),
    };
    let handle = std::thread::spawn(move || {
        serve_http(listener, 4 * 1024 * 1024, ServerConfig::default_inmemory(), None, Some(1), gates)
            .expect("serve HTTP");
    });
    handle.join().expect("accept loop thread");
    let mut response = Vec::new();
    // The accept-loop join does not join the worker; its gate guard records latency
    // before its stream closes, so EOF orders the counter reads after that write.
    client.read_to_end(&mut response).unwrap();
    let response = String::from_utf8(response).unwrap();
    let status: u16 = response.lines().next().unwrap().split_whitespace().nth(1).unwrap().parse().unwrap();
    assert_eq!(status, 200);
    assert_eq!(GLOBAL_RPC_COUNTER.load(Ordering::Relaxed), rpc_before + 1, "RPC counter must have incremented");
    assert!(GLOBAL_LATENCY_NS_TOTAL.load(Ordering::Relaxed) > latency_before, "latency total must have advanced");
    assert_eq!(
        GLOBAL_LATENCY_FAST.load(Ordering::Relaxed)
            + GLOBAL_LATENCY_MID.load(Ordering::Relaxed)
            + GLOBAL_LATENCY_SLOW.load(Ordering::Relaxed),
        buckets_before + 1,
        "one latency bucket must have incremented"
    );
}
