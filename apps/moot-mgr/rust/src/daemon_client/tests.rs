// codechi:test zit
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use std::time::Duration;

use super::*;
use super::max_proxy_response_bytes::MAX_PROXY_RESPONSE_BYTES;
use super::parse_port_file_contents::parse_port_file_contents;
use super::proxy_get_error::ProxyGetError;
use super::read_capped_response::read_capped_response;
use super::timeout::TIMEOUT;

// ── parse_port_file_contents (daemon.port resolution) ─────────────────────

#[test]
fn parse_port_file_contents_accepts_decimal_with_newline() {
    assert_eq!(parse_port_file_contents("4243\n"), Some(4243));
    assert_eq!(parse_port_file_contents("4242"), Some(4242));
    assert_eq!(parse_port_file_contents("  5000  "), Some(5000));
}

#[test]
fn parse_port_file_contents_rejects_empty_zero_and_garbage() {
    assert_eq!(parse_port_file_contents(""), None);
    assert_eq!(parse_port_file_contents("\n"), None);
    assert_eq!(parse_port_file_contents("0"), None);
    assert_eq!(parse_port_file_contents("not-a-port"), None);
}

// ── parse_base_url ────────────────────────────────────────────────────────

#[test]
fn parse_base_url_standard() {
    assert_eq!(
        parse_base_url("http://127.0.0.1:4242"),
        Some(("127.0.0.1".to_string(), 4242))
    );
}

#[test]
fn parse_base_url_custom_port() {
    assert_eq!(
        parse_base_url("http://127.0.0.1:9000"),
        Some(("127.0.0.1".to_string(), 9000))
    );
}

#[test]
fn parse_base_url_with_trailing_slash() {
    // Path after the host:port is stripped; host+port are still resolved.
    assert_eq!(
        parse_base_url("http://127.0.0.1:4242/api/lattice"),
        Some(("127.0.0.1".to_string(), 4242))
    );
}

#[test]
fn parse_base_url_rejects_https() {
    // Only http:// is supported (loopback daemon is plain HTTP).
    assert_eq!(parse_base_url("https://127.0.0.1:4242"), None);
}

#[test]
fn parse_base_url_rejects_no_port() {
    assert_eq!(parse_base_url("http://127.0.0.1"), None);
}

#[test]
fn parse_base_url_rejects_garbage() {
    assert_eq!(parse_base_url("not-a-url"), None);
    assert_eq!(parse_base_url(""), None);
}

// ── read_capped_response — size-cap boundaries over in-memory bytes ────────
//
// These unit tests exercise the private `read_capped_response` with in-memory
// bytes and a fixed one-hour remaining budget, so no result depends on the
// clock. Tests of public `get` against a live loopback server live in the
// integration and validation programs, tests/integration/daemon_client_inline_tests.rs
// and tests/validation/daemon_client_inline_tests.rs.

/// Read response `parts` in memory at `cap`, returning the typed result.
fn raw_response_capped(parts: Vec<Vec<u8>>, cap: u64) -> Result<Vec<u8>, ProxyGetError> {
    read_capped_response(std::io::Cursor::new(parts.concat()), cap, || {
        Ok(Duration::from_secs(60 * 60))
    })
}

fn patterned_body(len: usize) -> Vec<u8> {
    (0..len).map(|i| (i % 251) as u8).collect()
}

fn framed_response(body: &[u8], content_length: bool) -> Vec<u8> {
    let mut response = b"HTTP/1.0 200 OK\r\nConnection: close\r\n".to_vec();
    if content_length {
        response.extend_from_slice(format!("Content-Length: {}\r\n", body.len()).as_bytes());
    }
    response.extend_from_slice(b"\r\n");
    response.extend_from_slice(body);
    response
}

/// The capped core's result must be `Ok` holding the whole expected body. An
/// `Err` fails with its variant named, not as a dumped body.
fn assert_exact_ok_body(actual: Result<Vec<u8>, ProxyGetError>, expected: &[u8]) {
    match actual {
        Ok(body) => assert!(
            body.as_slice() == expected,
            "actual Ok(body), {} bytes; expected Ok(body), {} bytes with byte[i] = i % 251, whole-body equality",
            body.len(),
            expected.len()
        ),
        Err(error) => panic!(
            "actual Err({error:?}); expected Ok(body), {} bytes with byte[i] = i % 251",
            expected.len()
        ),
    }
}

/// Boundary vectors use a 64 KiB cap, matching the Swift twin
/// `ARIAProxyBodyCapTests`. `max_proxy_response_bytes_is_10_mib` pins the
/// production 10 MiB cap.
const TEST_CAP: u64 = 64 * 1024;

/// Pins the production byte cap and the total budget. The Swift port uses the
/// same 10 MiB cap and a 3 s request budget (`ariaSession`), so changing either
/// here is a contract change, not a test fix.
#[test]
fn max_proxy_response_bytes_is_10_mib() {
    assert_eq!(MAX_PROXY_RESPONSE_BYTES, 10 * 1024 * 1024);
    assert_eq!(TIMEOUT, Duration::from_secs(3));
}

/// A Content-Length body of exactly the cap is refused, never returned.
#[test]
fn content_length_refuses_body_at_cap() {
    let body = patterned_body(TEST_CAP as usize);
    // Compare the variant exactly. Mapping an accepted body to its length keeps
    // a wrong Ok from dumping 64 KiB into the failure message.
    assert_eq!(
        raw_response_capped(vec![framed_response(&body, true)], TEST_CAP)
            .map(|received| received.len()),
        Err(ProxyGetError::ResponseTooLarge),
        "a Content-Length body of exactly the 64 KiB cap must be refused as ResponseTooLarge"
    );
}

/// A close-delimited body of exactly the cap is refused, never returned.
#[test]
fn close_delimited_refuses_body_at_cap() {
    let body = patterned_body(TEST_CAP as usize);
    assert_eq!(
        raw_response_capped(vec![framed_response(&body, false)], TEST_CAP)
            .map(|received| received.len()),
        Err(ProxyGetError::ResponseTooLarge),
        "a close-delimited body of exactly the 64 KiB cap must be refused as ResponseTooLarge"
    );
}

/// A Content-Length body one byte under the cap is returned byte for byte.
#[test]
fn content_length_accepts_body_one_byte_under_cap() {
    let body = patterned_body((TEST_CAP - 1) as usize);
    assert_exact_ok_body(
        raw_response_capped(vec![framed_response(&body, true)], TEST_CAP),
        &body,
    );
}

/// A close-delimited body one byte under the cap is returned byte for byte.
#[test]
fn close_delimited_accepts_body_one_byte_under_cap() {
    let body = patterned_body((TEST_CAP - 1) as usize);
    assert_exact_ok_body(
        raw_response_capped(vec![framed_response(&body, false)], TEST_CAP),
        &body,
    );
}
