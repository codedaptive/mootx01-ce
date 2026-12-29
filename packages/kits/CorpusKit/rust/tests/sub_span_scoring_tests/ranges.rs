// codechi:test zut
use super::*;

// ── §1: sub_span_ranges — deterministic segmentation ─────────────────────────

#[test]
fn sub_span_ranges_empty_text_yields_empty() {
    let ranges = sub_span_scoring::sub_span_ranges("", 32, 8);
    assert!(ranges.is_empty(), "empty text must produce no ranges");
}

#[test]
fn sub_span_ranges_punctuation_only_yields_empty() {
    let ranges = sub_span_scoring::sub_span_ranges("   .,!?---   ", 4, 0);
    assert!(ranges.is_empty(), "punctuation-only text must produce no ranges");
}

#[test]
fn sub_span_ranges_single_token_yields_one_range() {
    let ranges = sub_span_scoring::sub_span_ranges("hello", 4, 0);
    assert_eq!(ranges.len(), 1, "single token must produce one range");
    assert_eq!(ranges[0], (0, 5), "'hello' = 5 bytes; range must be (0, 5)");
}

#[test]
fn sub_span_ranges_two_tokens_inside_window_yields_single_range() {
    let text = "hello world";
    let ranges = sub_span_scoring::sub_span_ranges(text, 4, 0);
    assert_eq!(ranges.len(), 1, "two tokens in a 4-token window must be one range");
    assert_eq!(ranges[0].0, 0, "range start must be 0");
    // "hello world" = 11 bytes; span covers all of it.
    assert_eq!(ranges[0].1, 11, "span length must cover 'hello world' = 11 bytes");
}

#[test]
fn sub_span_ranges_eight_tokens_window4_overlap0_yields_two_ranges() {
    // "n1 n2 n3 n4 t1 t2 t3 t4" — 8 tokens; window=4, stride=4 → 2 spans.
    // Byte layout (all ASCII):
    //   "n1"(0-1) " "(2) "n2"(3-4) " "(5) "n3"(6-7) " "(8) "n4"(9-10) " "(11)
    //   "t1"(12-13) " "(14) "t2"(15-16) " "(17) "t3"(18-19) " "(20) "t4"(21-22)
    let text = "n1 n2 n3 n4 t1 t2 t3 t4";
    let ranges = sub_span_scoring::sub_span_ranges(text, 4, 0);
    assert_eq!(ranges.len(), 2, "8 tokens with window=4 overlap=0 must produce 2 ranges");
    // Window 0: "n1 n2 n3 n4" — bytes [0, 11).
    assert_eq!(ranges[0], (0, 11), "window 0 must start at 0, length 11");
    let span0 = &text.as_bytes()[ranges[0].0..ranges[0].0 + ranges[0].1];
    assert_eq!(std::str::from_utf8(span0).unwrap(), "n1 n2 n3 n4");
    // Window 1: "t1 t2 t3 t4" — bytes [12, 23).
    assert_eq!(ranges[1], (12, 11), "window 1 must start at 12, length 11");
    let span1 = &text.as_bytes()[ranges[1].0..ranges[1].0 + ranges[1].1];
    assert_eq!(std::str::from_utf8(span1).unwrap(), "t1 t2 t3 t4");
}

#[test]
fn sub_span_ranges_overlap_stitches_adjacent_windows() {
    // "a b c d e f" — 6 tokens, window=4, overlap=2, stride=2.
    //   Window 0: tokens[0..3] = "a b c d"
    //   Window 1: tokens[2..5] = "c d e f"
    let text = "a b c d e f";
    let ranges = sub_span_scoring::sub_span_ranges(text, 4, 2);
    assert_eq!(ranges.len(), 2, "6 tokens with window=4 overlap=2 must produce 2 ranges");
    let span0 = extract_span(text, ranges[0]);
    let span1 = extract_span(text, ranges[1]);
    assert_eq!(span0, "a b c d", "window 0 must cover 'a b c d'; got '{span0}'");
    assert_eq!(span1, "c d e f", "window 1 must cover 'c d e f'; got '{span1}'");
}

#[test]
fn sub_span_ranges_window_larger_than_tokens_yields_single_span() {
    let text = "alpha beta gamma"; // 3 tokens
    let ranges = sub_span_scoring::sub_span_ranges(text, 32, 8);
    assert_eq!(ranges.len(), 1, "3 tokens in a 32-token window must produce 1 range");
    let span = extract_span(text, ranges[0]);
    assert_eq!(span, "alpha beta gamma");
}

#[test]
fn sub_span_ranges_ascii_digits_are_token_characters() {
    // "h2o co2" — two tokens: "h2o" and "co2" (digits are in-token).
    let text = "h2o co2";
    let ranges = sub_span_scoring::sub_span_ranges(text, 4, 0);
    assert_eq!(ranges.len(), 1, "'h2o' and 'co2' are single tokens; both fit in window=4");
    let span = extract_span(text, ranges[0]);
    assert_eq!(span, "h2o co2");
}
