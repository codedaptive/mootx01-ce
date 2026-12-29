//! `HttpReadApi::topology_estates_response`: the `GET /api/topology/estates` reply.

use super::{merge_admin_sections, HttpReadApi};
use crate::topology_estates_payload::TopologyEstatesPayload;

impl HttpReadApi {
    /// One row per hosted estate of the merged admin section `/api/estates` serves, read the
    /// same way, with counts from the estate's stored topology snapshot. A failed estates
    /// read is 500 as on `/api/estates`; an estate whose snapshot is missing or unreadable,
    /// or a store that is not open, gives a pending row.
    pub(super) fn topology_estates_response(&self) -> (u16, String, Vec<u8>) {
        let Ok(base) = self.manager.lock().unwrap().estates_payload() else {
            return self.internal_error("estates read failed");
        };
        let hosted = merge_admin_sections(Some(&self.admin.lock().unwrap().payload()), base.admin.as_ref());
        let manager = self.manager.lock().unwrap();
        let entries = hosted.iter().flat_map(|section| &section.hosted);
        self.encode_ok(&TopologyEstatesPayload::build(
            entries.map(|entry| (entry, manager.topology_snapshot_counts(&entry.estate_uuid))),
        ))
    }
}
