// codechi:test zit
//! Coaching cadence and the coaching block's size budget (E).

use aria_mcp::{
    mode_session_state::{CoachingSnapshot, ModeSessionState},
    periodic_coach::render_block,
};

// MARK: - E. Coaching cadence

#[test]
fn should_coach_fires_at_cadence() {
    let state = ModeSessionState::new();
    state.set_coaching_calls_x(5);

    // Fire 4 calls — no coaching.
    for _ in 0..4 {
        state.record_call("moot_estate_status", None);
        assert!(!state.should_coach(), "should_coach must be false before cadence");
    }

    // 5th call triggers coaching.
    state.record_call("moot_estate_status", None);
    assert!(state.should_coach(), "should_coach must be true at cadence");
}

#[test]
fn should_coach_false_when_disabled() {
    let state = ModeSessionState::new();
    state.set_coaching_calls_x(0); // 0 = off
    for _ in 0..50 {
        state.record_call("moot_estate_status", None);
    }
    assert!(!state.should_coach(), "Coaching must be off when coaching_calls_x == 0");
}

/// Gate: the coaching block must stay within a ~80-token budget.
///
/// Token estimation: LLM tokenizers average ~4-6 bytes/token for English prose.
/// 80 tokens * 6 bytes = 480 bytes; we use 500 bytes as the limit.
///
/// How it fails if reverted: a template expansion producing multi-paragraph output
/// or a very long Modes line would exceed 500 bytes and the assert fires before
/// the regression ships.
#[test]
fn coaching_block_under_token_cap() {
    let mut tool_counts = std::collections::HashMap::new();
    tool_counts.insert("moot_memory_search".to_string(), 40);
    tool_counts.insert("moot_memory_get".to_string(), 20);
    tool_counts.insert("moot_file_memory".to_string(), 15);
    tool_counts.insert("moot_confirm_memory".to_string(), 8);
    tool_counts.insert("moot_file_fact".to_string(), 7);
    tool_counts.insert("moot_estate_status".to_string(), 5);
    tool_counts.insert("moot_list_lenses".to_string(), 5);
    let mut bigram_counts = std::collections::HashMap::new();
    bigram_counts.insert("moot_memory_search→moot_memory_get".to_string(), 18);
    let mut mode_attr = std::collections::HashMap::new();
    mode_attr.insert("Recall".to_string(), 60);
    mode_attr.insert("Filing".to_string(), 25);
    mode_attr.insert("Lenses".to_string(), 10);
    mode_attr.insert("Vault".to_string(), 5);
    let snapshot = CoachingSnapshot {
        total_calls: 100,
        tool_counts,
        bigram_counts,
        mode_attribution_counts: mode_attr,
    };
    let block = render_block(&snapshot);
    let byte_len = block.len();
    assert!(
        byte_len <= 500,
        "Coaching block must stay ≤ 500 bytes (~80 tokens); got {} bytes:\n{}",
        byte_len, block
    );
}
