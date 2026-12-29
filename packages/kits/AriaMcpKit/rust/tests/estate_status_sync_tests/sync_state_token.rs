// codechi:test rit
//! `format_sync_state_token` vocabulary: the canonical idle, enabled and
//! in-process tokens, and camelCase syncing direction tokens.

use convergence_kit::types::SyncState;
use genius_locus_kit::format_sync_state_token;

// ---------------------------------------------------------------------------
// Test 6: vocabulary parity — format_sync_state_token matches dispatch output
// ---------------------------------------------------------------------------

/// The `format_sync_state_token` function that backs dispatch must produce the
/// correct tokens for the canonical states. This is a unit-level parity check
/// that the vocabulary table is implemented correctly in the Rust port.
#[test]
fn format_sync_state_token_vocabulary_parity() {
    // None backend, disabled.
    assert_eq!(
        format_sync_state_token(&SyncState::Disabled, "none"),
        "none (idle)",
        "Disabled NoSyncEngine must produce 'none (idle)'"
    );

    // None backend, enabled.
    assert_eq!(
        format_sync_state_token(
            &SyncState::Enabled {
                zone: "test.zone".to_string(),
                last_push_secs: None,
                last_pull_secs: None,
            },
            "none"
        ),
        "none (enabled, zone: test.zone)",
        "Enabled NoSyncEngine must produce 'none (enabled, zone: test.zone)'"
    );

    // Federation enabled — must say "in-process" not "enabled".
    assert_eq!(
        format_sync_state_token(
            &SyncState::Enabled {
                zone: "federation.zone".to_string(),
                last_push_secs: None,
                last_pull_secs: None,
            },
            "federation"
        ),
        "federation (in-process, zone: federation.zone)",
        "Enabled Federation must produce 'federation (in-process, zone: …)'"
    );

    // The token "connected" must never appear for any input.
    let tokens = [
        format_sync_state_token(&SyncState::Disabled, "none"),
        format_sync_state_token(&SyncState::Disabled, "cloudkit"),
        format_sync_state_token(&SyncState::Disabled, "federation"),
        format_sync_state_token(
            &SyncState::Enabled {
                zone: "z".to_string(),
                last_push_secs: None,
                last_pull_secs: None,
            },
            "none",
        ),
        format_sync_state_token(
            &SyncState::Enabled {
                zone: "z".to_string(),
                last_push_secs: None,
                last_pull_secs: None,
            },
            "cloudkit",
        ),
        format_sync_state_token(
            &SyncState::Enabled {
                zone: "z".to_string(),
                last_push_secs: None,
                last_pull_secs: None,
            },
            "federation",
        ),
    ];
    for token in &tokens {
        assert!(
            !token.contains("connected"),
            "Token 'connected' must never appear in sync vocabulary; got: {token}"
        );
    }
}

// ---------------------------------------------------------------------------
// Parity gate: Syncing direction tokens use camelCase rawValue format.
//
// Regression guard: direction tokens are camelCase (the shared vocabulary
// in SyncEngineAPI.swift), never PascalCase Debug output.
// ---------------------------------------------------------------------------

/// Syncing direction tokens must be camelCase rawValues, not PascalCase Debug.
/// Matches the shared vocabulary contract in SyncEngineAPI.swift.
#[test]
fn syncing_direction_tokens_are_camelcase_matching_swift_rawvalue() {
    use convergence_kit::types::SyncDirection;

    assert_eq!(
        format_sync_state_token(&SyncState::Syncing { direction: SyncDirection::Bidirectional }, "cloudkit"),
        "cloudkit (syncing, direction: bidirectional)",
        "Bidirectional must use camelCase rawValue to match Swift SyncDirection.rawValue"
    );

    assert_eq!(
        format_sync_state_token(&SyncState::Syncing { direction: SyncDirection::PushOnly }, "cloudkit"),
        "cloudkit (syncing, direction: pushOnly)",
        "PushOnly must use camelCase rawValue to match Swift SyncDirection.rawValue"
    );

    assert_eq!(
        format_sync_state_token(&SyncState::Syncing { direction: SyncDirection::PullOnly }, "cloudkit"),
        "cloudkit (syncing, direction: pullOnly)",
        "PullOnly must use camelCase rawValue to match Swift SyncDirection.rawValue"
    );

    // Guard: PascalCase Debug format must NOT appear in any syncing token
    let directions = [SyncDirection::Bidirectional, SyncDirection::PushOnly, SyncDirection::PullOnly];
    let bad_forms = ["Bidirectional", "PushOnly", "PullOnly"];
    for dir in &directions {
        let token = format_sync_state_token(&SyncState::Syncing { direction: *dir }, "cloudkit");
        for bad in &bad_forms {
            assert!(
                !token.contains(bad),
                "PascalCase Debug form '{bad}' must not appear in sync token; got: {token}"
            );
        }
    }
}
