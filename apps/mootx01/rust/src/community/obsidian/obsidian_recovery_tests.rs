// codechi:test zit
use super::is_retryable;
use crate::community::obsidian::persisted_sync_state::PersistedSyncState;

fn state(reason: Option<&str>, retryable: Option<bool>) -> PersistedSyncState {
    PersistedSyncState {
        enabled: true,
        interrupted_reason: reason.map(Into::into),
        interrupted_retryable: retryable,
        ..Default::default()
    }
}

#[test]
fn retryable_only_with_a_retryable_interruption_somewhere() {
    // Swift retry :503-522: a persisted reason needs retryable == true, a
    // runtime interruption must be retryable, and one of the two must exist.
    let cases = [
        (None, None, None, false),
        (Some("error"), Some(true), None, true),
        (Some("error"), Some(false), None, false),
        (Some("error"), None, None, false),
        (None, Some(true), None, false),
        (None, None, Some(true), true),
        (None, None, Some(false), false),
        (Some("error"), Some(true), Some(false), false),
        (Some("error"), Some(false), Some(true), false),
    ];
    for (reason, persisted, runtime, expected) in cases {
        assert_eq!(is_retryable(&state(reason, persisted), runtime), expected, "{reason:?} {persisted:?} {runtime:?}");
    }
}
