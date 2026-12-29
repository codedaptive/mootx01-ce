//! The Origin predicate against its contract table.

/// The origin predicate accepts loopback and refuses spoofed origins (MOOT_MGR_SPEC:1173-1178).
#[test]
fn origin_predicate_matches_contract_table() {
    let rows = [
        (None, true),
        (Some(""), true),
        (Some("http://127.0.0.1:8080"), true),
        (Some("http://localhost:9000"), true),
        (Some("http://[::1]:1234"), true),
        (Some("http://evil.example.com"), false),
        (Some("http://192.168.1.5"), false),
        (Some("http://localhost.evil"), false),
        (Some("http://127.0.0.1.evil"), false),
        (Some("http://[::1].evil"), false),
        (Some("http://localhost@evil.example"), false),
        (Some("null"), false),
        (Some("http://localhost.evil"), false),
        (Some("http://127.0.0.1/path"), false),
    ];
    for (origin, expected) in rows {
        assert_eq!(moot_mgr::http_read_api::is_origin_allowed(origin), expected, "origin {origin:?}");
    }
}
