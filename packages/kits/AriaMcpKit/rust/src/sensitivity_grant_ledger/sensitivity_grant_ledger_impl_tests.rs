// codechi:test rit
//! Grant lifecycle tests of `SensitivityGrantLedger`: expiry, independence,
//! lock, restart, ceiling and snapshot.
use super::sensitivity_grant_ledger_test_support::utc;
use super::{SensitivityGrantLedger, SensitivityTier};

#[test]
fn restricted_grant_is_live_immediately() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000; // 2025-07-04T15:00:00Z
    ledger.grant_restricted_in(now, utc);
    assert!(ledger.is_restricted_granted(now));
}

#[test]
fn restricted_grant_expires_at_next_midnight_not_before() {
    let ledger = SensitivityGrantLedger::new();
    let granted_at = 1_751_641_200_000; // 2025-07-04T15:00:00Z
    ledger.grant_restricted_in(granted_at, utc);

    let just_before_midnight = 1_751_673_599_000; // 2025-07-04T23:59:59Z
    assert!(ledger.is_restricted_granted(just_before_midnight));

    let at_midnight = 1_751_673_600_000; // 2025-07-05T00:00:00Z
    assert!(!ledger.is_restricted_granted(at_midnight));
}

#[test]
fn restricted_grant_at_midnight_lasts_full_following_day() {
    let ledger = SensitivityGrantLedger::new();
    let granted_at = 1_751_587_200_000; // 2025-07-04T00:00:00Z
    ledger.grant_restricted_in(granted_at, utc);
    assert!(ledger.is_restricted_granted(1_751_673_599_000)); // 2025-07-04T23:59:59Z
    assert!(!ledger.is_restricted_granted(1_751_673_600_000)); // 2025-07-05T00:00:00Z
}

#[test]
fn secret_grant_expires_after_30_minutes_fixed() {
    let ledger = SensitivityGrantLedger::new();
    let granted_at = 1_751_641_200_000;
    ledger.grant_secret(granted_at);
    assert!(ledger.is_secret_granted(granted_at + 29 * 60 * 1000));
    assert!(!ledger.is_secret_granted(granted_at + 30 * 60 * 1000));
}

#[test]
fn secret_grant_is_fixed_not_sliding() {
    let ledger = SensitivityGrantLedger::new();
    let granted_at = 1_751_641_200_000;
    ledger.grant_secret(granted_at);
    let _ = ledger.is_secret_granted(granted_at + 10 * 60 * 1000);
    let _ = ledger.is_secret_granted(granted_at + 20 * 60 * 1000);
    assert!(!ledger.is_secret_granted(granted_at + 31 * 60 * 1000));
}

#[test]
fn tiers_are_independent() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000;
    ledger.grant_restricted_in(now, utc);
    assert!(ledger.is_restricted_granted(now));
    assert!(!ledger.is_secret_granted(now));
}

#[test]
fn lock_drops_both_tiers_immediately() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000;
    ledger.grant_restricted_in(now, utc);
    ledger.grant_secret(now);
    ledger.lock();
    assert!(!ledger.is_restricted_granted(now));
    assert!(!ledger.is_secret_granted(now));
}

#[test]
fn fresh_ledger_starts_locked() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000;
    assert!(!ledger.is_restricted_granted(now));
    assert!(!ledger.is_secret_granted(now));
    assert!(ledger.live_tier(now).is_none());
    assert!(ledger.ceiling_sensitivity(now).is_none());
}

#[test]
fn new_ledger_instance_simulates_restart_locked() {
    let ledger1 = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000;
    ledger1.grant_secret(now);
    assert!(ledger1.is_secret_granted(now));

    let ledger2 = SensitivityGrantLedger::new();
    assert!(!ledger2.is_secret_granted(now));
}

#[test]
fn ceiling_sensitivity_prefers_secret_when_both_live() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000;
    ledger.grant_restricted_in(now, utc);
    ledger.grant_secret(now);
    assert_eq!(ledger.live_tier(now), Some(SensitivityTier::Secret));
    assert_eq!(ledger.ceiling_sensitivity(now), Some(locus_kit::adjectives::AdjectiveSensitivity::Secret));
}

#[test]
fn ceiling_sensitivity_restricted_only() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000;
    ledger.grant_restricted_in(now, utc);
    assert_eq!(ledger.ceiling_sensitivity(now), Some(locus_kit::adjectives::AdjectiveSensitivity::Restricted));
}

#[test]
fn grant_state_snapshot_returns_tier_and_expiry() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000; // 2025-07-04T15:00:00Z

    // No grant: None.
    assert!(ledger.grant_state_snapshot(now).is_none());

    // Restricted grant: returns (Restricted, next_midnight).
    ledger.grant_restricted_in(now, utc);
    let (tier, expires) = ledger.grant_state_snapshot(now).expect("should be Some");
    assert_eq!(tier, SensitivityTier::Restricted);
    // Expiry should be 2025-07-05T00:00:00Z = 1_751_673_600_000 ms.
    assert_eq!(expires, 1_751_673_600_000);

    // Secret grant supersedes restricted in snapshot.
    ledger.grant_secret(now);
    let (tier2, expires2) = ledger.grant_state_snapshot(now).expect("should be Some");
    assert_eq!(tier2, SensitivityTier::Secret);
    // Secret expires 30 min after now.
    assert_eq!(expires2, now + 30 * 60 * 1000);
}

#[test]
fn grant_state_snapshot_returns_none_after_lock() {
    let ledger = SensitivityGrantLedger::new();
    let now = 1_751_641_200_000;
    ledger.grant_secret(now);
    assert!(ledger.grant_state_snapshot(now).is_some());
    ledger.lock();
    assert!(ledger.grant_state_snapshot(now).is_none());
}
