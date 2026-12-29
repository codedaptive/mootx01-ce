// codechi:test zut
use super::*;

#[test]
fn default_claim_limit_is_the_production_value() {
    assert_eq!(CONTENT_DRAIN_CLAIM_LIMIT, 2048);
    assert_eq!(content_drain_claim_limit(), 2048);
}
