//! Setup shared by the memory list tests: the fixture snapshot provider, its
//! shared newtype, and the row and snapshot builders.

use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListError, MemoryListFilter, MemoryListProjection,
    MemoryListSnapshot, MemoryListSnapshotProvider, MemoryListSnapshotRow,
};
use serde_json::{Map, Value};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const ESTATE: &str = "33333333-3333-4333-8333-333333333333";
/// The event time the fixture rows share unless a test sets its own. It is
/// 2023-11-14T22:13:20Z in epoch milliseconds, the instant the projection
/// tests render. Equal event times make the order fall to the UUID tie-break.
pub(super) const SHARED_EVENT_TIME: i64 = 1_700_000_000_000;

pub(super) struct Provider {
    pub(super) authorization: Mutex<MemoryListAuthorization>,
    pub(super) snapshot: Mutex<MemoryListSnapshot>,
}

impl MemoryListSnapshotProvider for Provider {
    fn authorize(&self, _: Option<Uuid>) -> Result<MemoryListAuthorization, MemoryListError> {
        Ok(self.authorization.lock().unwrap().clone())
    }

    fn capture_authorized_inventory(
        &self,
        _: &MemoryListAuthorization,
        _: &str,
        _: Option<&str>,
        _: Option<MemoryListFilter>,
    ) -> Result<MemoryListSnapshot, MemoryListError> {
        Ok(self.snapshot.lock().unwrap().clone())
    }

    fn revalidate(&self, _: &MemoryListAuthorization) -> Result<(), MemoryListError> { Ok(()) }
}

// Newtype wrapper so we can implement the external trait for a shared provider.
// Arc<Provider> cannot implement an external trait directly (orphan rule).
pub(super) struct SharedProvider(pub(super) Arc<Provider>);

impl MemoryListSnapshotProvider for SharedProvider {
    fn authorize(&self, requested: Option<Uuid>) -> Result<MemoryListAuthorization, MemoryListError> {
        self.0.as_ref().authorize(requested)
    }

    fn capture_authorized_inventory(
        &self,
        authorization: &MemoryListAuthorization,
        wing: &str,
        room: Option<&str>,
        filter: Option<MemoryListFilter>,
    ) -> Result<MemoryListSnapshot, MemoryListError> {
        self.0.as_ref().capture_authorized_inventory(authorization, wing, room, filter)
    }

    fn revalidate(&self, authorization: &MemoryListAuthorization) -> Result<(), MemoryListError> {
        self.0.as_ref().revalidate(authorization)
    }
}

pub(super) fn uuid(value: &str) -> Uuid { Uuid::parse_str(value).unwrap() }

fn projection(subject: Option<&str>, provenance: Option<&str>, context: Option<&str>, weight: i64) -> MemoryListProjection {
    Map::from_iter([
        ("subject".to_owned(), subject.map_or(Value::Null, |value| Value::String(value.to_owned()))),
        ("provenance".to_owned(), provenance.map_or(Value::Null, |value| Value::String(value.to_owned()))),
        ("context".to_owned(), context.map_or(Value::Null, |value| Value::String(value.to_owned()))),
        ("weight".to_owned(), Value::Number(weight.into())),
    ])
}

pub(super) fn row(id: &str, subject: Option<&str>) -> MemoryListSnapshotRow {
    MemoryListSnapshotRow {
        memory_id: uuid(id),
        event_time: SHARED_EVENT_TIME,
        ancestry_ids: vec![uuid("11111111-1111-4111-8111-111111111111"), uuid("22222222-2222-4222-8222-222222222222")],
        ancestry_names: vec!["Agentic Memory".to_owned(), "inbox".to_owned()],
        eligibility_state: "current".to_owned(),
        visibility_state: "bulk_exportable".to_owned(),
        projection: projection(subject, Some("agent"), None, 7),
    }
}

pub(super) fn snapshot(rows: Vec<MemoryListSnapshotRow>) -> MemoryListSnapshot {
    MemoryListSnapshot {
        estate_id: uuid(ESTATE), authorization_generation: "generation-1".to_owned(),
        drawer_rows: rows.len(), node_rows: 2, serialized_row_bytes: 128, rows,
    }
}
