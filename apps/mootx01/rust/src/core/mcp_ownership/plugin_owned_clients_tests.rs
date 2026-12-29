// codechi:test zut
use super::*;

/// Pins the exact client-to-plugin table. Any change to the deferred
/// clients is a deliberate edit, and this test records it.
#[test]
fn plugin_owned_clients_is_exactly_claude_and_codex() {
    let expected: &[(&str, &str)] = &[
        ("claude-code", "mootx01@mootx01"),
        ("codex", "mootx01@mootx01"),
    ];
    assert_eq!(plugin_owned_clients(), expected);
}
