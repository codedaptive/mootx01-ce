// codechi:test zit
use super::super::*;
use super::support::*;
use std::io::Read;
use std::net::TcpStream;
use std::sync::atomic::Ordering;

// ── Loopback guard blocks non-loopback --http ─────────────────────────

#[test]
fn g1_non_loopback_http_exits_64_zero_requests_sorted_shape() {
    // Non-loopback URL (example.com): guard must fire before any connection
    // is made. Cheap validity check for exit code and serialized shape.
    let (_stub_port, request_count, _) = counting_stub();
    let result = resolve_transport(Some("http://example.com"), None);
    assert!(result.is_err(), "non-loopback URL must be rejected");
    let outcome = result.unwrap_err();
    assert_eq!(outcome.code, 64);
    // Assert the exact serialized string (sorted keys).
    let stdout_str = serialize_stdout(outcome.stdout.as_ref().unwrap());
    assert_eq!(
        stdout_str,
        r#"{"error":"'--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'http://example.com'","ok":false}"#
    );
    // Zero requests to the counting stub (the stub is on a different port
    // and the guard fires before any socket is opened anyway).
    assert_eq!(request_count.load(Ordering::SeqCst), 0);

    // The 0.0.0.0 sub-case is the DISCRIMINATING one: on this platform
    // 0.0.0.0 as a connect target reaches loopback, so a "reject-after-POST"
    // or "probe-before-validate" implementation WOULD hit the counting stub
    // bound on that port. The correct guard rejects 0.0.0.0 before
    // constructing any connection, keeping the count at zero even when a
    // route exists through 0.0.0.0 → loopback.
    let (stub_port_00, count_00, accepted_00) = counting_stub();
    let url_00 = format!("http://0.0.0.0:{stub_port_00}");
    let result_00 = resolve_transport(Some(&url_00), None);
    assert!(result_00.is_err(), "0.0.0.0 URL must be rejected");
    let outcome_00 = result_00.unwrap_err();
    assert_eq!(outcome_00.code, 64);
    let stdout_00 = serialize_stdout(outcome_00.stdout.as_ref().unwrap());
    assert_eq!(
        stdout_00,
        format!(
            r#"{{"error":"'--http' must be a loopback HTTP URL (e.g. http://127.0.0.1:4242), got 'http://0.0.0.0:{stub_port_00}'","ok":false}}"#
        )
    );
    // The sentinel's response proves it was accepted. Loopback accepts are
    // FIFO, so every stray connection before it is counted and announced
    // first. Drain those announcements, then retire only the sentinel.
    let mut sentinel = TcpStream::connect(("127.0.0.1", stub_port_00)).unwrap();
    sentinel.set_read_timeout(Some(std::time::Duration::from_secs(5))).unwrap();
    sentinel.read_exact(&mut [0; 1]).unwrap();
    for _ in 0..count_00.load(Ordering::SeqCst) {
        accepted_00.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
    }
    count_00.fetch_sub(1, Ordering::SeqCst);
    assert_eq!(count_00.load(Ordering::SeqCst), 0, "0.0.0.0 guard must send zero requests");
}

// ── Path guard: only the JSON-RPC root resolves ───────────────────────

#[test]
fn bl01_control_plane_path_is_refused() {
    // The daemon serves POST /api/control/unlock on the same
    // loopback listener as the JSON-RPC endpoint, and that route grants a
    // sensitivity tier on a fresh timestamp alone. botLink is a JSON-RPC
    // transport and must never address anything but the root.
    //
    // Enforced at resolve_transport rather than inside
    // validate_loopback_http, whose tests pin path-accepting behaviour; this
    // is its only caller, so the invariant is identical either way.
    for url in [
        "http://127.0.0.1:4242/api/control/unlock",
        "http://127.0.0.1:4242/api/control/lock",
        "http://localhost:4242/api/graph",
        "http://[::1]:4242/x",
    ] {
        let err = resolve_transport(Some(url), None)
            .err()
            .unwrap_or_else(|| panic!("{url} must be refused"));
        assert_eq!(err.code, 64, "{url} must exit 64");
    }
}

#[test]
fn bl01_root_path_still_resolves() {
    // The fix must not cost botLink its actual job: both spellings of the
    // JSON-RPC endpoint still resolve a transport.
    for url in ["http://127.0.0.1:4242", "http://127.0.0.1:4242/"] {
        assert!(
            resolve_transport(Some(url), Some("pinned")).is_ok(),
            "{url} must still resolve"
        );
    }
}

// ── Transport select: bad --http with --db exits 64 ────────────

#[test]
fn p2_bad_http_with_db_still_exits_64() {
    // --http is validated first; a bad URL exits 64 even when --db is set.
    let result = resolve_transport(Some("https://127.0.0.1:4242"), Some("mydb"));
    assert!(result.is_err());
    assert_eq!(result.unwrap_err().code, 64);
}
