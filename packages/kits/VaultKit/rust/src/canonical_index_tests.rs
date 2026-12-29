// codechi:test rit
use crate::canonical_index::CanonicalIndex;

#[test]
fn composed_lookup_returns_decomposed_stored_key() {
    let keys = [String::from("cafe\u{0301}.md")];
    let index = CanonicalIndex::new(&keys);
    assert_eq!(index.stored_key("caf\u{e9}.md"), Some("cafe\u{0301}.md"));
}

#[test]
fn exact_key_is_found() {
    let keys = [String::from("plain.md")];
    let index = CanonicalIndex::new(&keys);
    assert_eq!(index.stored_key("plain.md"), Some("plain.md"));
}

#[test]
fn non_equivalent_key_is_not_found() {
    let keys = [String::from("caf\u{e9}.md")];
    let index = CanonicalIndex::new(&keys);
    assert_eq!(index.stored_key("cafe.md"), None);
}

#[test]
fn first_equivalent_stored_key_wins() {
    let keys = [String::from("cafe\u{0301}.md"), String::from("caf\u{e9}.md")];
    let index = CanonicalIndex::new(&keys);
    assert_eq!(index.stored_key("caf\u{e9}.md"), Some("cafe\u{0301}.md"));
}

#[test]
fn default_index_finds_nothing() {
    let index = CanonicalIndex::default();
    assert_eq!(index.stored_key("plain.md"), None);
}
