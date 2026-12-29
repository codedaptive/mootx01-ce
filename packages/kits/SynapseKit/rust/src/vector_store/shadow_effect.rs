//! One entry of a shadow mutation session's effect log: what a participant
//! did inside the session, replayed onto the store's hot state when the
//! transaction commits.

use uuid::Uuid;

pub(super) enum ShadowEffect {
    Begin(String, i64, u64),
    Inherit(String, i64, u64),
    Payload { model: String, generation: i64, row_id: Uuid, bytes: i64, epoch: Option<u64> },
    Clear,
    Publish(String, i64),
    Abandon(String),
}
