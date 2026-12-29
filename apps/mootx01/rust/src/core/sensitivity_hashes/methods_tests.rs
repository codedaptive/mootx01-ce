// codechi:test rit
use super::*;
use super::super::test_support::pair;

/// Setting one tier leaves the other as it was.
#[test]
fn set_tier_preserves_the_other_tier() {
    let mut hashes = SensitivityHashes { restricted: Some(pair(1, 2)), secret: None };
    hashes.set_tier(SensitivityTier::Secret, pair(3, 4));
    assert_eq!(hashes.restricted, Some(pair(1, 2)));
    assert_eq!(hashes.secret, Some(pair(3, 4)));
}
