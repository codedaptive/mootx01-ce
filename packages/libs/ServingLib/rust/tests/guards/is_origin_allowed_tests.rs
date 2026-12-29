// codechi:test zit
use serving_lib::is_origin_allowed;

#[test]
fn is_origin_allowed_accepts_only_absent_or_exact_loopback_origins() {
    let cases: [(&str, Option<&str>, bool); 23] = [
        ("absent", None, true),
        ("empty", Some(""), true),
        ("SP and HTAB only", Some(" \t"), true),
        ("http localhost", Some("http://localhost"), true),
        ("https 127.0.0.1 with port", Some("https://127.0.0.1:8443"), true),
        ("http [::1] with port", Some("http://[::1]:4242"), true),
        ("upper case scheme and host", Some("HTTP://LOCALHOST:80"), true),
        ("SP and HTAB around localhost:4242", Some(" \thttp://localhost:4242\t "), true),
        ("lookalike suffix", Some("http://localhost.evil"), false),
        ("lookalike ip suffix", Some("http://127.0.0.1.evil"), false),
        ("userinfo after host", Some("http://localhost@evil.example"), false),
        ("path after host", Some("http://localhost/x"), false),
        ("colon without port", Some("http://localhost:"), false),
        ("non-digit port", Some("http://localhost:8a"), false),
        ("non-ASCII digit port is refused", Some("http://localhost:\u{0663}"), false),
        ("foreign origin", Some("https://evil.example"), false),
        ("null origin", Some("null"), false),
        ("NBSP around localhost", Some("\u{00A0}http://localhost\u{00A0}"), false),
        ("U+3000 around localhost", Some("\u{3000}http://localhost\u{3000}"), false),
        ("VT around localhost", Some("\u{000B}http://localhost\u{000B}"), false),
        ("FF around localhost", Some("\u{000C}http://localhost\u{000C}"), false),
        ("NBSP around 127.0.0.1:4242", Some("\u{00A0}http://127.0.0.1:4242\u{00A0}"), false),
        ("VT around 127.0.0.1:4242", Some("\u{000B}http://127.0.0.1:4242\u{000B}"), false),
    ];
    for (row, origin, allowed) in cases {
        assert_eq!(is_origin_allowed(origin), allowed, "row: {row}");
    }
}
