// codechi:test rit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListError, MemoryListPage, MemoryListService, MemoryListSnapshotProvider,
};
use aria_mcp::v2::memory_list_snapshot_provider::{
    AriaMemoryListSnapshotProvider, MemoryListAuthorizationAuthority, MemoryListAuthorizedContext,
};
use genius_locus_kit::{EstateCoordinator, EstateHandle};
use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials,
};
use uuid::Uuid;

use super::support::{request, row, service, snapshot, ESTATE, FIRST, NOW, UNAVAILABLE_MESSAGE};

fn assert_inventory_unavailable(case: &str, result: Result<MemoryListPage, MemoryListError>) {
    let error = result.expect_err(case);
    assert_eq!(
        (error.code, error.retryable, error.message.as_str()),
        ("inventory_unavailable", true, UNAVAILABLE_MESSAGE),
        "{case}"
    );
}

/// An authority that answers one fixed context for `estate_handle`, with the
/// generation each revalidation reads taken from `generations` in turn (the last
/// one repeats).
struct Authority {
    estate_handle: EstateHandle,
    generations: Vec<&'static str>,
    revalidations: AtomicUsize,
}

impl Authority {
    fn context(&self, generation: &str) -> MemoryListAuthorizedContext {
        MemoryListAuthorizedContext {
            estate_id: Uuid::from_bytes(self.estate_handle.estate_uuid),
            estate_handle: self.estate_handle,
            caller_binding: "caller-a".to_owned(),
            context_id: "context-a".to_owned(),
            policy_version: "policy-v1".to_owned(),
            authorization_generation: generation.to_owned(),
        }
    }
}

impl MemoryListAuthorizationAuthority for Authority {
    fn authorize_memory_list(&self, _: Option<Uuid>) -> Result<MemoryListAuthorizedContext, MemoryListError> {
        Ok(self.context(self.generations[0]))
    }

    fn revalidate_memory_list(
        &self,
        _: &MemoryListAuthorization,
    ) -> Result<MemoryListAuthorizedContext, MemoryListError> {
        let call = self.revalidations.fetch_add(1, Ordering::SeqCst);
        Ok(self.context(self.generations[call.min(self.generations.len() - 1)]))
    }
}

/// One empty in-memory estate in a coordinator of its own, as the production
/// provider reads it.
fn coordinator_with_estate() -> (Arc<Mutex<EstateCoordinator>>, EstateHandle) {
    let coordinator = Arc::new(Mutex::new(EstateCoordinator::new()));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coordinator.lock().unwrap().open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
    (coordinator, handle)
}

fn production_provider(
    coordinator: Arc<Mutex<EstateCoordinator>>,
    authority: Authority,
) -> AriaMemoryListSnapshotProvider<Authority> {
    AriaMemoryListSnapshotProvider::new(coordinator, authority, aria_mcp::result_composer::iso8601_flex, || Ok(None))
}

/// Each trigger refuses with the same code, message and retryable flag: a
/// provider failure that is not a size limit (the estate is no longer open), a
/// repeated memory_id in the snapshot, and a snapshot of another estate.
#[test]
fn memory_list_refuses_inventory_unavailable_on_each_trigger() {
    let (coordinator, handle) = coordinator_with_estate();
    coordinator.lock().unwrap().close(&handle).expect("the estate closes");
    let closed = MemoryListService::new(
        production_provider(
            coordinator,
            Authority { estate_handle: handle, generations: vec!["generation-1"], revalidations: AtomicUsize::new(0) },
        ),
        Uuid::from_bytes(handle.estate_uuid),
    );
    assert_inventory_unavailable("provider failure", closed.list(request("Agentic Memory", None), NOW));

    let (duplicated, _) = service(snapshot(ESTATE, vec![row(FIRST), row(FIRST)]));
    assert_inventory_unavailable("duplicate memory_id", duplicated.list(request("Agentic Memory", None), NOW));

    let (foreign, _) = service(snapshot(Uuid::from_u128(0x4444), vec![row(FIRST)]));
    assert_inventory_unavailable("estate mismatch", foreign.list(request("Agentic Memory", None), NOW));
}

/// A generation that changes between the revalidations around the capture
/// refuses the whole snapshot as `inventory_unavailable`, the refusal INTERFACE
/// names for a failed revalidation. Swift's provider throws a typed
/// `authorizationChanged`, which its service renders as the same refusal.
#[test]
fn refuses_changed_authorization() {
    let (coordinator, handle) = coordinator_with_estate();
    let provider = production_provider(
        coordinator,
        Authority {
            estate_handle: handle,
            generations: vec!["generation-1", "generation-2"],
            revalidations: AtomicUsize::new(0),
        },
    );
    let authorization = provider.authorize(None).expect("the first read authorizes");
    let refused = provider
        .capture_authorized_inventory(&authorization, "Agentic Memory", None, None)
        .expect_err("a changed generation refuses the capture");
    assert_eq!(
        (refused.code, refused.retryable, refused.message.as_str()),
        ("inventory_unavailable", true, UNAVAILABLE_MESSAGE),
    );
}
