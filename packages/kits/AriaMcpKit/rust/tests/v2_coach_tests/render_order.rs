// codechi:test rit
//! Hint rendering: the hint precedes the coaching block (T7), and the hint line survives the 512-scalar body clamp (T8).

// ---------------------------------------------------------------------------
// T7. Hint precedes coaching block
// ---------------------------------------------------------------------------

/// Gate: when a hint fires AND the periodic coaching block fires on the same
/// call, the hint line must appear BEFORE the coaching block in content[0].text.
///
/// Builds a minimal success envelope directly and applies hint then coaching
/// block in order using known sentinel strings. Compares the byte positions of
/// the actual hint line and the actual coaching block — not a proxy like
/// `rfind("\n\n")`.
#[test]
fn hint_precedes_coaching_block_in_text() {
    use aria_mcp::v2::render::{apply_coaching_block, apply_hint};

    let base = serde_json::json!({
        "content": [{"type": "text", "text": "operation result"}],
        "structuredContent": {"surface_version": "v2"},
        "isError": false
    });

    let hint_text = "Use a shorter query for better results.";
    let coach_block = "--- coaching block ---";

    // Hint applied first, then coaching block — the order the dispatcher uses.
    let with_hint = apply_hint(base, hint_text);
    let with_both = apply_coaching_block(with_hint, coach_block);

    let body = with_both["content"][0]["text"]
        .as_str()
        .expect("T7: content[0].text must be a string");

    let hint_line = format!("\nhint: {}", hint_text);
    let hint_pos = body
        .find(&hint_line)
        .expect("T7: hint line must be present in combined text");
    let block_pos = body
        .find(coach_block)
        .expect("T7: coaching block must be present in combined text");

    assert!(
        hint_pos < block_pos,
        "T7: hint line must appear BEFORE the coaching block; \
         hint at byte {hint_pos}, block at byte {block_pos}.\nText: {body:?}"
    );
}

// ---------------------------------------------------------------------------
// T8. 512-scalar body clamp; hint line survives unclamped
// ---------------------------------------------------------------------------

/// Gate: `compact_text` clamps a body to EXACTLY 512 Unicode scalars.
/// `apply_hint` appends `"\nhint: <text>"` AFTER the clamped body; the hint
/// line itself is NOT clamped. Both functions are called directly so the
/// pre-hint body length is fully controlled and the assertion is exact.
#[test]
fn body_clamped_hint_survives_unclamped() {
    use aria_mcp::v2::render::{apply_hint, compact_text};

    // Build a 513-scalar body and verify compact_text clamps to exactly 512.
    let long_body: String = "a".repeat(513);
    let clamped = compact_text(&long_body);
    assert_eq!(
        clamped.chars().count(),
        512,
        "T8: compact_text must clamp a 513-scalar body to exactly 512 scalars"
    );

    // Build a minimal success envelope with the already-clamped text.
    let base = serde_json::json!({
        "content": [{"type": "text", "text": clamped}],
        "structuredContent": {"surface_version": "v2"},
        "isError": false
    });

    let hint_text = "hint text that survives the clamp";
    let with_hint = apply_hint(base, hint_text);

    let body = with_hint["content"][0]["text"]
        .as_str()
        .expect("T8: content[0].text must be a string");

    // Combined text must exceed 512 scalars because the hint is appended
    // after the 512-scalar clamped body.
    assert!(
        body.chars().count() > 512,
        "T8: combined text must exceed 512 scalars after hint is appended; \
         got {} scalars",
        body.chars().count()
    );

    // The full hint line must be present intact.
    let expected_hint_line = format!("\nhint: {}", hint_text);
    assert!(
        body.contains(&expected_hint_line),
        "T8: full hint line must survive unclamped; text: {body:?}"
    );

    // structuredContent["hint"] must equal the hint text.
    let sc_hint = with_hint["structuredContent"]["hint"]
        .as_str()
        .expect("T8: structuredContent[\"hint\"] must be a string");
    assert_eq!(
        sc_hint, hint_text,
        "T8: structuredContent[\"hint\"] must equal the hint text"
    );
}
