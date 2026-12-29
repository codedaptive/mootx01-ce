// codechi:test zut
use std::collections::BTreeMap;

use crate::canonical_batch::canonical_batch;

#[test]
fn canonical_batch_keeps_first_key_and_last_value() {
    let cases = [
        ("nfd first", vec![("cafe\u{301}", 1), ("caf\u{e9}", 2)], vec![("cafe\u{301}", 2)]),
        ("nfc first", vec![("caf\u{e9}", 1), ("cafe\u{301}", 2)], vec![("caf\u{e9}", 2)]),
        ("kelvin", vec![("K", 1), ("\u{212a}", 2)], vec![("K", 2)]),
        ("distinct", vec![("a", 1), ("b", 2)], vec![("a", 1), ("b", 2)]),
        ("empty", vec![], vec![]),
    ];
    for (name, pairs, expected) in cases {
        let pairs = pairs.into_iter().map(|(key, value)| (key.to_owned(), value));
        let expected = expected.into_iter().map(|(key, value)| (key.to_owned(), value)).collect::<BTreeMap<_, _>>();
        assert_eq!(canonical_batch(pairs), expected, "{name}");
    }
}
