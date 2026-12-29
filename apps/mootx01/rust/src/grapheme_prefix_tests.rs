// codechi:test zut
use super::grapheme_prefix;

#[test]
fn grapheme_prefix_keeps_the_first_n_clusters() {
    let rows: &[(&str, &str, usize, &str)] = &[
        ("ascii shorter than n", "abc", 5, "abc"),
        ("ascii cut", "abcdef", 3, "abc"),
        ("flags cut at 2", "🇯🇵🇯🇵🇯🇵", 2, "🇯🇵🇯🇵"),
        ("combining sequence cut at 1", "e\u{301}x", 1, "e\u{301}"),
        ("zwj family is one cluster", "👨\u{200D}👩\u{200D}👧z", 1, "👨\u{200D}👩\u{200D}👧"),
        ("n = 0", "abc", 0, ""),
        ("empty input", "", 3, ""),
    ];
    for (name, input, n, expected) in rows {
        assert_eq!(grapheme_prefix(input, *n), *expected, "row: {name}");
    }
}
