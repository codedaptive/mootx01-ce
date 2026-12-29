use observer_sink::EventRow;

use crate::api_payloads::EventPayload;

/// Project an `EventRow` to its metadata-only wire payload. An empty estate row
/// id projects to `None` so the wire carries null, never "".
pub fn project_event(e: &EventRow) -> EventPayload {
    EventPayload {
        ts: persistence_kit::timestamp::format_iso8601_epoch_seconds(e.ts_epoch),
        kind: e.kind.clone(),
        noun_type: e.noun_type,
        estate: e.estate.clone(),
        dropbox: e.dropbox_id.clone(),
        drawer_id: if e.estate_row_id.is_empty() {
            None
        } else {
            Some(e.estate_row_id.clone())
        },
    }
}
