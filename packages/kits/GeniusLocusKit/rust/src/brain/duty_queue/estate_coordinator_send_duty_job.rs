// brain/duty_queue/estate_coordinator_send_duty_job.rs — sends one duty job
// unless one is already pending on the stream.

use super::DutyKind;
use crate::brain::send_stamp::send_stamp;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn send_duty_job(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<bool, GeniusLocusKitError> {
        self.ensure_dreaming_queue(handle);
        let pending = {
            let map = self.dreaming_queues.borrow();
            let Some((queue, _)) = map.get(handle) else {
                return Err(Self::duty_failure(kind, "queue entry missing after ensure_dreaming_queue".to_string()));
            };
            queue
                .pending_count_for_stream(&kind.stream_id())
                .map_err(|e| Self::duty_failure(kind, format!("pending count: {e}")))?
        };
        if pending > 0 {
            self.duty_queued.borrow_mut().entry(*handle).or_default().insert(kind);
            return Ok(false);
        }
        let payload = serde_json::json!({
            "estateUUID": uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated().to_string().to_uppercase(),
            "duty": kind.wire_name(),
        });
        let payload = serde_json::to_vec(&payload)
            .map_err(|e| Self::duty_failure(kind, format!("payload: {e}")))?;
        let mut extensions = serde_json::Map::new();
        extensions.insert("duty".to_string(), serde_json::Value::String(kind.wire_name().to_string()));
        let mut map = self.dreaming_queues.borrow_mut();
        let Some((queue, hlc)) = map.get_mut(handle) else {
            return Err(Self::duty_failure(kind, "queue entry missing after ensure_dreaming_queue".to_string()));
        };
        let job = queuekit::Job {
            id: queuekit::JobId(uuid::Uuid::new_v4().simple().to_string()),
            stream_id: kind.stream_id(),
            submitted_at: send_stamp(hlc, now_millis)?,
            priority: 40,
            payload,
            extensions,
        };
        queue.send(&job).map_err(|e| Self::duty_failure(kind, format!("send: {e}")))?;
        drop(map);
        self.duty_queued.borrow_mut().entry(*handle).or_default().insert(kind);
        self.duty_census.borrow_mut().entry(*handle).or_default().queued_at_millis.entry(kind).or_insert(now_millis);
        Ok(true)
    }
}
