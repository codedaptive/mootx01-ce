// preferred_worker/coordination_policy.rs — CoordinationPolicy, the clocks and revision a
// selection runs under.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct CoordinationPolicy {
    pub registration_max_age_millis: i64,
    pub claim_duration_millis: i64,
    pub renew_before_expiry_millis: i64,
    pub future_skew_millis: i64,
    pub revision: String,
}
impl CoordinationPolicy {
    pub fn is_valid(&self)->bool {
        (1..=30*86_400_000).contains(&self.registration_max_age_millis)
            && (1..=86_400_000).contains(&self.claim_duration_millis)
            && (0..=self.claim_duration_millis).contains(&self.renew_before_expiry_millis)
            && (0..=300_000).contains(&self.future_skew_millis) && !self.revision.is_empty()
    }
}
impl Default for CoordinationPolicy {
    fn default() -> Self { Self { registration_max_age_millis: 86_400_000,
        claim_duration_millis: 3_600_000, renew_before_expiry_millis: 1_200_000,
        future_skew_millis: 300_000, revision: "preferred-worker-v1".into() } }
}
