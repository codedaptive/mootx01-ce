// codechi:test zit
//! Tests for the `NotFound` level: its result line and its distinctness from `Low` and `Single`.

use super::{result_line, DiscriminationLevel};

#[test]
fn not_found_result_line_contains_key_guidance() {
    let line = result_line(DiscriminationLevel::NotFound);
    assert!(line.contains("discrimination: not_found"), "line: {line}");
    assert!(line.contains("distinctive tokens"), "line: {line}");
    assert!(line.contains("moot_memory_search"), "line: {line}");
}

#[test]
fn not_found_is_distinct_from_low_and_single() {
    // not_found and low are separate variants — not_found means the token gate
    // fired (definitive absence), not just that scores were flat.
    assert_ne!(DiscriminationLevel::NotFound, DiscriminationLevel::Low);
    assert_ne!(DiscriminationLevel::NotFound, DiscriminationLevel::Single);
}
