// codechi:test rit
//! `EstateRegistry::new_inmemory_over_store`: the registry opens over the
//! caller's store, so the sensitivity-read audit event lands in that store's
//! `Storage`, and a `NewEstateDatabase` token classified on another storage is
//! refused.

use std::sync::Arc;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::audit::UnifiedAuditVerb;
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

#[test]
fn opens_over_caller_store_and_appends_sensitivity_audit_to_its_storage() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let token = match classify(&*storage).expect("classify fresh storage") {
        EstateDatabaseState::New(token) => token,
        state => panic!("fresh storage must be new, got {state:?}"),
    };
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None)
            .expect("build drawer store"),
    );
    let registry = EstateRegistry::new_inmemory_over_store(store, token, EstateOpening::TRANSIENT)
        .expect("open registry over caller's store");

    let before = storage.audit_log().count().expect("count audit events");
    let drawer_id = Uuid::new_v4();
    registry.coord.lock().unwrap()
        .record_sensitivity_read_under_grant(
            &registry.default.handle,
            AdjectiveSensitivity::Restricted,
            &drawer_id.to_string(),
            NOW,
        )
        .expect("record sensitivity read");

    let audit = storage.audit_log();
    assert_eq!(audit.count().expect("count audit events"), before + 1);
    let events = audit.events_for_row(drawer_id).expect("read drawer audit events");
    assert_eq!(events.len(), 1);
    assert_eq!(events[0].row_id, drawer_id);
    assert_eq!(events[0].verb, UnifiedAuditVerb::SensitivityReadUnderGrant.raw_value());
}

#[test]
fn refuses_token_classified_on_a_different_storage() {
    let classified_storage = InMemoryStorage::with_estate(Uuid::new_v4());
    let token = match classify(&classified_storage).expect("classify fresh storage") {
        EstateDatabaseState::New(token) => token,
        state => panic!("fresh storage must be new, got {state:?}"),
    };
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage, NOW, None).expect("build drawer store"),
    );

    assert!(EstateRegistry::new_inmemory_over_store(store, token, EstateOpening::TRANSIENT).is_err());
}
