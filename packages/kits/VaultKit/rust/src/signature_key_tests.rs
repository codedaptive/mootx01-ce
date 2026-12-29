// codechi:test zut
use super::signature_key;

#[test]
fn encodes_each_part_as_byte_length_colon_text() {
    // Collision pairs, distinct encodings: rows 1-2 join equal with U+001F, rows 3-4 concatenate equal.
    for (parts, expected) in [
        (vec!["a\u{1F}b", "c", "d", "e"], "3:a\u{1F}b1:c1:d1:e"),
        (vec!["a", "b\u{1F}c", "d", "e"], "1:a3:b\u{1F}c1:d1:e"),
        (vec!["ab", "c"], "2:ab1:c"),
        (vec!["a", "bc"], "1:a2:bc"),
        (vec!["10charsxx!"], "10:10charsxx!"),
    ] {
        assert_eq!(signature_key(&parts), expected, "{parts:?}");
    }
}

#[test]
fn empty_parts() {
    for (parts, expected) in [(vec!["", "", "", ""], "0:0:0:0:"), (vec![], "")] {
        assert_eq!(signature_key(&parts), expected, "{parts:?}");
    }
}

#[test]
fn non_ascii_uses_byte_length() {
    for (part, expected) in [("\u{E9}", "2:\u{E9}"), ("e\u{301}", "3:e\u{301}"), ("🦘", "4:🦘")] {
        assert_eq!(signature_key(&[part]), expected, "{part:?}");
    }
}

#[test]
fn nfc_and_nfd_differ() {
    assert_ne!(signature_key(&["\u{E9}"]), signature_key(&["e\u{301}"]));
    let angstrom = signature_key(&["\u{212B}"]);
    let decomposed = signature_key(&["A\u{30A}"]);
    assert_eq!(angstrom.as_bytes(), [0x33, 0x3A, 0xE2, 0x84, 0xAB]);
    assert_eq!(decomposed.as_bytes(), [0x33, 0x3A, 0x41, 0xCC, 0x8A]);
    assert_ne!(angstrom, decomposed);
}
