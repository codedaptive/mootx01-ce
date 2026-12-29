// codechi:test zit
use super::transition_disable;
use crate::obsidian::ObsidianStatus;

/// Disable from synchronizing preserves checkpoint fields.
///
/// Disable preserves vault content and reports a truthful checkpoint state.
#[test]
fn c6_u7_disable_preserves_checkpoint_from_synchronizing() {
    let status = ObsidianStatus::Synchronizing {
        pending_count: Some(3),
        total_count: Some(10),
        checkpoint_at: Some("2026-08-23T13:58:00Z".to_string()),
        record_count: Some(7),
    };
    let after = transition_disable(&status);
    assert_eq!(
        after,
        ObsidianStatus::Paused {
            checkpoint_at: Some("2026-08-23T13:58:00Z".to_string()),
            record_count: Some(7),
        }
    );
}

/// Disable from idle preserves checkpoint fields.
#[test]
fn c6_u8_disable_preserves_checkpoint_from_idle() {
    let status = ObsidianStatus::Idle {
        checkpoint_at: Some("2026-08-23T14:00:00Z".to_string()),
        record_count: Some(12),
    };
    let after = transition_disable(&status);
    assert_eq!(
        after,
        ObsidianStatus::Paused {
            checkpoint_at: Some("2026-08-23T14:00:00Z".to_string()),
            record_count: Some(12),
        }
    );
}

/// Disable from starting (no checkpoint) produces paused with no checkpoint.
///
/// If the service was never able to complete a sync, disable produces
/// paused with both checkpoint fields absent — not a contract violation.
#[test]
fn c6_u9_disable_from_starting_no_checkpoint() {
    let status = ObsidianStatus::Starting;
    let after = transition_disable(&status);
    assert_eq!(
        after,
        ObsidianStatus::Paused {
            checkpoint_at: None,
            record_count: None,
        }
    );
}
