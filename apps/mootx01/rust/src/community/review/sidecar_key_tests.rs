// codechi:test rit
use super::sidecar_key;
use crate::community::review::community_review_unlock::CommunityReviewUnlock;
use locus_kit::adjectives::AdjectiveSensitivity::Elevated;

#[test]
fn sidecar_key_combines_id_and_unlock_scope() {
    assert_eq!(sidecar_key("session", &CommunityReviewUnlock::new(Elevated, false)), "session@16");
    assert_eq!(sidecar_key("session", &CommunityReviewUnlock::new(Elevated, true)), "session@16-exportable");
}
