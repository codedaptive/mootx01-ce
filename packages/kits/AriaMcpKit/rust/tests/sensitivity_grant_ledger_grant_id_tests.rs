// codechi:test rit
use aria_mcp::sensitivity_grant_ledger::SensitivityGrantLedger;
use locus_kit::adjectives::AdjectiveSensitivity;
use uuid::Uuid;

const NOW: i64 = 1_751_641_200_000;
const MIDNIGHT_UTC: i64 = 1_751_673_600_000;

fn utc(_: i64) -> i64 { 0 }

#[test]
fn grant_ledger_mints_one_grant_id_per_grant() {
    let ledger = SensitivityGrantLedger::new();
    assert_eq!(ledger.live_grant(NOW), None);

    ledger.grant_restricted(NOW);
    let (tier, first) = ledger.live_grant(NOW).unwrap();
    assert_eq!(tier, AdjectiveSensitivity::Restricted);
    assert_ne!(first, Uuid::nil());
    assert_eq!(ledger.live_grant(NOW), Some((tier, first)));
    ledger.grant_restricted(NOW);
    let (tier, second) = ledger.live_grant(NOW).unwrap();
    assert_eq!(tier, AdjectiveSensitivity::Restricted);
    assert_ne!(second, first);
    assert_ne!(second, Uuid::nil());

    ledger.grant_secret(NOW);
    let (tier, first_secret) = ledger.live_grant(NOW).unwrap();
    assert_eq!(tier, AdjectiveSensitivity::Secret);
    assert_ne!(first_secret, Uuid::nil());
    assert_ne!(first_secret, second);
    assert_eq!(ledger.live_grant(NOW), Some((tier, first_secret)));
    ledger.grant_secret(NOW);
    let (tier, second_secret) = ledger.live_grant(NOW).unwrap();
    assert_eq!(tier, AdjectiveSensitivity::Secret);
    assert_ne!(second_secret, first_secret);
    assert_ne!(second_secret, Uuid::nil());
}

#[test]
fn grant_ledger_secret_grant_id_wins_when_both_live() {
    let ledger = SensitivityGrantLedger::new();
    ledger.grant_restricted_in(NOW, utc);
    let restricted = ledger.live_grant(NOW).unwrap();
    assert_eq!(restricted.0, AdjectiveSensitivity::Restricted);
    ledger.grant_secret(NOW);
    let secret = ledger.live_grant(NOW).unwrap();
    assert_eq!(secret.0, AdjectiveSensitivity::Secret);
    assert_ne!(secret.1, restricted.1);
    assert_eq!(ledger.live_grant(NOW + 1_799_999), Some(secret));
    assert_eq!(ledger.live_grant(NOW + 1_800_000), Some(restricted));
    assert_eq!(ledger.live_grant(MIDNIGHT_UTC), None);

    ledger.grant_secret(MIDNIGHT_UTC - 1);
    let secret = ledger.live_grant(MIDNIGHT_UTC).unwrap();
    assert_eq!(secret.0, AdjectiveSensitivity::Secret);
    assert_eq!(ledger.live_grant(MIDNIGHT_UTC + 1_799_999), None);
}

#[test]
fn grant_ledger_never_returns_an_expired_grant_id() {
    let ledger = SensitivityGrantLedger::new();
    ledger.grant_secret(NOW);
    assert_eq!(ledger.live_grant(NOW).unwrap().0, AdjectiveSensitivity::Secret);
    assert_eq!(ledger.live_grant(NOW + 1_800_001), None);
}

#[test]
fn grant_ledger_lock_clears_the_grant_id() {
    let ledger = SensitivityGrantLedger::new();
    ledger.grant_restricted_in(NOW, utc);
    let restricted = ledger.live_grant(NOW).unwrap().1;
    ledger.grant_secret(NOW);
    let secret = ledger.live_grant(NOW).unwrap().1;
    ledger.lock();
    assert_eq!(ledger.live_grant(NOW), None);
    assert_eq!(ledger.live_grant(NOW + 1_800_000), None);

    ledger.grant_restricted_in(NOW, utc);
    let replacement = ledger.live_grant(NOW).unwrap();
    assert_eq!(replacement.0, AdjectiveSensitivity::Restricted);
    assert_ne!(replacement.1, restricted);
    assert_ne!(replacement.1, secret);
}
