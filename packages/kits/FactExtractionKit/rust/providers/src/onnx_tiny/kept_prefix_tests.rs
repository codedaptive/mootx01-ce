// codechi:test zut
use super::*;

#[test]
fn kept_prefix_keeps_only_a_prefix_longer_than_the_rest() {
    let rows: [(&str, &[u32], &[u32], usize); 8] = [
        ("empty cache", &[], &[1, 2, 3], 0),
        ("longer prefix than rest", &[1, 2, 3, 4, 9], &[1, 2, 3, 4, 5], 4),
        ("prefix equal to rest", &[1, 2, 7, 7], &[1, 2, 3, 4], 0),
        ("prefix shorter than rest", &[1, 9], &[1, 2, 3], 0),
        ("same prompt keeps one token to feed", &[1, 2, 3, 4], &[1, 2, 3, 4], 3),
        ("cache holds prompt and output", &[1, 2, 3, 4, 5, 6], &[1, 2, 3, 8], 3),
        ("cache shorter than prompt", &[1, 2, 3], &[1, 2, 3, 4], 3),
        ("first token differs", &[9, 2, 3], &[1, 2, 3], 0),
    ];
    for (name, cached, prompt, expected) in rows {
        assert_eq!(kept_prefix(cached, prompt), expected, "{name}");
    }
}
