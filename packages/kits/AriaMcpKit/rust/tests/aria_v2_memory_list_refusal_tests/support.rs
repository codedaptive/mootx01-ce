//! Shared setup for the memory-list refusal pieces: the fixed ids, the provider
//! double and the service, snapshot and request builders.

use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListError, MemoryListFilter, MemoryListRequest, MemoryListService,
    MemoryListSnapshot, MemoryListSnapshotProvider, MemoryListSnapshotRow,
};
use serde_json::{json, Map};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const ESTATE: Uuid = Uuid::from_u128(0x3333_3333_3333_4333_8333_3333_3333_3333);
pub(super) const FIRST: Uuid = Uuid::from_u128(0x1000_0000_0000_4000_8000_0000_0000_0000);
pub(super) const SECOND: Uuid = Uuid::from_u128(0x8000_0000_0000_4000_8000_0000_0000_0000);
pub(super) const UNAVAILABLE_MESSAGE: &str = "The complete authorized memory inventory is unavailable.";

/// A provider double whose authorization and snapshot the test can change
/// between calls; the service owns the provider, the test keeps the handles.
pub(super) struct Fake {
    authorization: Arc<Mutex<MemoryListAuthorization>>,
    snapshot: Arc<Mutex<MemoryListSnapshot>>,
}

impl MemoryListSnapshotProvider for Fake {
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

    fn revalidate(&self, _: &MemoryListAuthorization) -> Result<(), MemoryListError> {
        Ok(())
    }
}

pub(super) fn authorization(context_id: &str) -> MemoryListAuthorization {
    MemoryListAuthorization {
        caller_binding: "caller-a".to_owned(),
        context_id: context_id.to_owned(),
        policy_version: "policy-v1".to_owned(),
    }
}

pub(super) fn row(memory_id: Uuid) -> MemoryListSnapshotRow {
    MemoryListSnapshotRow {
        memory_id,
        event_time: NOW,
        ancestry_ids: Vec::new(),
        ancestry_names: vec!["Agentic Memory".to_owned()],
        eligibility_state: "current".to_owned(),
        visibility_state: "bulk_exportable".to_owned(),
        projection: Map::from_iter([("event_time".to_owned(), json!("2023-11-14T22:13:20Z"))]),
    }
}

pub(super) fn snapshot(estate_id: Uuid, rows: Vec<MemoryListSnapshotRow>) -> MemoryListSnapshot {
    MemoryListSnapshot {
        estate_id,
        authorization_generation: "generation-1".to_owned(),
        drawer_rows: rows.len(),
        node_rows: 1,
        serialized_row_bytes: 128,
        rows,
    }
}

/// A service over a two-row snapshot, so a one-row page always issues a cursor.
pub(super) fn service(
    snapshot: MemoryListSnapshot,
) -> (MemoryListService<Fake>, Arc<Mutex<MemoryListAuthorization>>) {
    let auth = Arc::new(Mutex::new(authorization("context-a")));
    let fake = Fake { authorization: Arc::clone(&auth), snapshot: Arc::new(Mutex::new(snapshot)) };
    (MemoryListService::new(fake, ESTATE), auth)
}

pub(super) fn request(wing: &str, cursor: Option<&str>) -> MemoryListRequest {
    MemoryListRequest {
        estate_id: None,
        wing: wing.to_owned(),
        room: None,
        filter: None,
        limit: 1,
        cursor: cursor.map(str::to_owned),
    }
}
