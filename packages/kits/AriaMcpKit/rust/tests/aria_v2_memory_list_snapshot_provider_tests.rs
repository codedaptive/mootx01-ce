// codechi:test rit
//! The production snapshot provider over a real coordinator, through the
//! crate's public v2 API. The vectors for the inventory's capture-provenance
//! admission and the crate-only `public_projection` are the unit tests in
//! `src/v2/memory_list_snapshot_provider/memory_list_snapshot_provider_tests.rs`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListError, MemoryListFilter, MemoryListSnapshotProvider,
};
use aria_mcp::v2::memory_list_snapshot_provider::{
    AriaMemoryListSnapshotProvider, MemoryListAuthorizationAuthority, MemoryListAuthorizedContext,
};
use genius_locus_kit::EstateCoordinator;
use locus_kit::{
    adjectives::AdjectiveSensitivity,
    drawer_operational::CaptureChannel,
    drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame,
    provenance::Sensitivity as ProvenanceSensitivity,
};
use uuid::Uuid;

struct Authority {
    context: MemoryListAuthorizedContext,
    revalidations: AtomicUsize,
}

impl MemoryListAuthorizationAuthority for Authority {
    fn authorize_memory_list(
        &self,
        requested: Option<Uuid>,
    ) -> Result<MemoryListAuthorizedContext, MemoryListError> {
        if requested.is_some_and(|estate| estate != self.context.estate_id) {
            return Err(MemoryListError::operational(
                "inventory_unavailable",
                "wrong estate",
                false,
            ));
        }
        Ok(self.context.clone())
    }

    fn revalidate_memory_list(
        &self,
        _: &MemoryListAuthorization,
    ) -> Result<MemoryListAuthorizedContext, MemoryListError> {
        self.revalidations.fetch_add(1, Ordering::SeqCst);
        Ok(self.context.clone())
    }
}

fn opened_provider() -> (
    AriaMemoryListSnapshotProvider<SharedAuthority>,
    Arc<Authority>,
    Uuid,
) {
    let coordinator = Arc::new(Mutex::new(EstateCoordinator::new()));
    let handle = {
        let mut coordinator = coordinator.lock().unwrap();
        let store: Arc<dyn DrawerStore> =
            Arc::new(InMemoryDrawerStore::new(1_700_000_000, None).unwrap());
        coordinator
            .open(store, OwnerCredentials::new("owner"), 0, 100)
            .unwrap()
    };
    {
        let coordinator = coordinator.lock().unwrap();
        let mut normal = CaptureFrame::new(
            "normal memory",
            CaptureChannel::Typed,
            "inbox",
            LatticeAnchor::udc("000"),
            "agent",
            "embed-v1",
        );
        normal.wing = Some("Agentic Memory".to_owned());
        normal.sensitivity = AdjectiveSensitivity::Normal;
        // Drawer capture takes epoch milliseconds.
        coordinator.capture(&handle, normal, 1_700_000_000_000).unwrap();

        let mut restricted = CaptureFrame::new(
            "restricted memory",
            CaptureChannel::Typed,
            "inbox",
            LatticeAnchor::udc("000"),
            "agent",
            "embed-v1",
        );
        restricted.wing = Some("Agentic Memory".to_owned());
        restricted.sensitivity = AdjectiveSensitivity::Restricted;
        coordinator
            .capture(&handle, restricted, 1_700_000_001_000)
            .unwrap();

        for (content, room, raw) in [
            (
                "elevated provenance control",
                "other",
                ProvenanceSensitivity::Elevated,
            ),
            (
                "restricted provenance hidden",
                "inbox",
                ProvenanceSensitivity::Restricted,
            ),
            (
                "secret provenance hidden",
                "inbox",
                ProvenanceSensitivity::Secret,
            ),
        ] {
            let mut frame = CaptureFrame::new(
                content,
                CaptureChannel::Typed,
                room,
                LatticeAnchor::udc("000"),
                "agent",
                "embed-v1",
            );
            frame.wing = Some("Agentic Memory".to_owned());
            frame.subject = Some(content.to_owned());
            frame.provenance_sensitivity = raw;
            coordinator.capture(&handle, frame, 1_700_000_002_000).unwrap();
        }
    }
    let estate_id = Uuid::from_bytes(handle.estate_uuid);
    let authority = Arc::new(Authority {
        context: MemoryListAuthorizedContext {
            estate_id,
            estate_handle: handle,
            caller_binding: "caller-a".to_owned(),
            context_id: "context-a".to_owned(),
            policy_version: "policy-v1".to_owned(),
            authorization_generation: "generation-1".to_owned(),
        },
        revalidations: AtomicUsize::new(0),
    });
    let provider =
        AriaMemoryListSnapshotProvider::new(Arc::clone(&coordinator), SharedAuthority(Arc::clone(&authority)), aria_mcp::result_composer::iso8601_flex, || Ok(None));
    (provider, authority, estate_id)
}

/// The provider owns its authority; the test keeps a second handle to read the
/// revalidation count. The trait and `Arc` are both foreign to this test
/// crate, so the shared handle is a local newtype.
struct SharedAuthority(Arc<Authority>);

impl MemoryListAuthorizationAuthority for SharedAuthority {
    fn authorize_memory_list(
        &self,
        requested: Option<Uuid>,
    ) -> Result<MemoryListAuthorizedContext, MemoryListError> {
        self.0.authorize_memory_list(requested)
    }

    fn revalidate_memory_list(
        &self,
        authorization: &MemoryListAuthorization,
    ) -> Result<MemoryListAuthorizedContext, MemoryListError> {
        self.0.revalidate_memory_list(authorization)
    }
}

#[test]
fn captures_complete_scope_with_fixed_bulk_ceiling_and_three_revalidations() {
    let (provider, authority, estate_id) = opened_provider();
    let authorization = provider.authorize(Some(estate_id)).unwrap();
    let snapshot = provider
        .capture_authorized_inventory(
            &authorization,
            "Agentic Memory",
            Some("inbox"),
            Some(MemoryListFilter::MissingSubject),
        )
        .unwrap();

    assert_eq!(snapshot.estate_id, estate_id);
    assert_eq!(snapshot.rows.len(), 1);
    assert_eq!(snapshot.rows[0].ancestry_names, ["Agentic Memory", "inbox"]);
    assert_eq!(
        snapshot.rows[0].projection,
        serde_json::Map::from_iter([
            (
                "fetch".to_owned(),
                serde_json::json!({
                    "tool": "moot_memory_get",
                    "arguments": {"memory_id": snapshot.rows[0].memory_id.hyphenated().to_string()},
                }),
            ),
            // Every list row carries when its event happened.
            ("event_time".to_owned(), serde_json::json!("2023-11-14T22:13:20Z")),
        ]),
    );
    assert!(!snapshot.rows[0].projection.contains_key("subject"));
    assert!(!snapshot.rows[0].projection.contains_key("context"));
    assert!(!snapshot.rows[0].projection.contains_key("weight"));
    assert_eq!(snapshot.rows[0].visibility_state, "bulk_exportable");
    assert_eq!(authority.revalidations.load(Ordering::SeqCst), 3);

    let elevated = provider
        .capture_authorized_inventory(&authorization, "Agentic Memory", Some("other"), None)
        .unwrap();
    assert_eq!(elevated.rows.len(), 1);
    assert_eq!(
        elevated.rows[0].projection["subject"],
        "elevated provenance control"
    );
}
