// codechi:test zit
use serving_lib::{FirstPartyAuthProtocol as P, ReplayWindow};

#[test]
fn replay_window_admit() {
    let rows: [(&str, Vec<u64>, Vec<bool>); 6] = [
        ("sequence zero rejected", vec![0], vec![false]),
        ("in-order admission", vec![1, 2, 3, 1, 2, 3], vec![true, true, true, false, false, false]),
        ("out-of-order admission", vec![5, 3, 4, 3, 5], vec![true, true, true, false, false]),
        ("window edges", vec![200, 200 - 127, 200 - 128, 1], vec![true, true, false, false]),
        ("large jump clears window", vec![1, 1_000, 1, 999, 1_000], vec![true, true, false, true, false]),
        ("overflow refused", vec![u64::MAX, u64::MAX], vec![true, false]),
    ];
    for (name, sequences, expected) in rows {
        let mut window = ReplayWindow::new();
        let admitted: Vec<bool> = sequences.iter().map(|s| window.admit(*s)).collect();
        assert_eq!(admitted, expected, "{name}");
    }
}

#[test]
fn overflow_refused() {
    let mut window = ReplayWindow::new();
    assert!(!window.is_exhausted());
    assert!(window.admit(u64::MAX));
    assert!(window.is_exhausted());
}

#[test]
fn base64url_shape() {
    let rows: [(&[u8], &str); 3] = [
        (&[0xFB, 0xEF, 0xBE], "----"),
        (&[0xFF, 0xFF], "__8"),
        (b"ABC", "QUJD"),
    ];
    for (bytes, expected) in rows {
        assert_eq!(P::base64url_encode(bytes), expected);
        assert_eq!(P::base64url_decode(expected).as_deref(), Some(bytes), "{expected}");
    }
}

#[test]
fn base64url_rejects_malformed() {
    for input in ["QUJD=", "QU+D", "QU/D", " QUJD", "", "QUJDR"] {
        assert_eq!(P::base64url_decode(input), None, "{input:?}");
    }
}

#[test]
fn base64url_rejects_non_canonical_pad_bits() {
    let rows: [(usize, &str); 2] = [
        (P::SESSION_IDENTIFIER_BYTE_COUNT, "AAAAAAAAAAAAAAAAAAAAAA"),
        (P::MAC_BYTE_COUNT, "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"),
    ];
    for (count, canonical) in rows {
        assert_eq!(P::base64url_encode(&vec![0u8; count]), canonical);
        let alias = format!("{}B", &canonical[..canonical.len() - 1]);
        assert_eq!(P::base64url_decode(&alias), None, "{alias}");
    }
}

#[test]
fn sequence_header_is_canonical() {
    let rows: [(&str, Option<u64>); 11] = [
        ("1", Some(1)),
        ("18446744073709551615", Some(u64::MAX)),
        ("0", None),
        ("01", None),
        ("+1", None),
        ("-1", None),
        (" 1", None),
        ("1 ", None),
        ("", None),
        ("1.0", None),
        ("18446744073709551616", None),
    ];
    for (raw, expected) in rows {
        assert_eq!(P::parse_sequence_header(raw), expected, "{raw:?}");
    }
    assert_eq!(P::format_sequence_header(42), "42");
}
