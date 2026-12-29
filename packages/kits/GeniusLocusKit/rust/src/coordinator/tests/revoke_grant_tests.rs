// codechi:test rit
//! Grant revocation: storage failures and the write-before-read order.
use super::*;
use super::support::*;

/// A grant-store failure in `revoke_grant` reports `GrantError::StorageFailure`
/// carrying the storage error's text, never `GrantNotFound` (GENIUSLOCUSKIT_SPEC
/// I-9). The grant store is backed by a `FaultingStorage` whose `grants`
/// reads and counts fail, so the revoke's existence check fails before
/// anything is written.
#[test]
fn revoke_grant_store_failure_is_storage_failure_not_grant_not_found() {
    use persistence_kit::inmemory::InMemoryStorage;
    use persistence_kit::test_support::{FaultCell, FaultingStorage};
    let (mut coord, h) = open_one();
    let cell = FaultCell::for_table_including_count("grants");
    let faulting: Arc<dyn persistence_kit::storage::Storage> = Arc::new(FaultingStorage::new(
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4())),
        cell.clone(),
    ));
    coord.set_grant_store(h, GrantStore::new(faulting).expect("grant store"));
    cell.arm(persistence_kit::error::StorageError::BackendUnavailable {
        reason: "INJECTED_GRANT_FAULT".to_string(),
    });
    match coord.revoke_grant(&h, uuid::Uuid::new_v4(), 1_780_272_000.0) {
        Err(GrantError::StorageFailure(text)) => assert_eq!(text, "grant store storage failure: backend unavailable: INJECTED_GRANT_FAULT"),
        other => panic!("expected StorageFailure, got {other:?}"),
    }
}

// ── revoke writes before it reads (GENIUSLOCUSKIT_SPEC § grant revocation
// order).──────────────────────────

/// Open one estate whose grant store sits on storage the test keeps, and
/// issue one mediated (mode 1) grant so the vault holds its scope key.
fn revoke_first_issue_one() -> (
    EstateCoordinator,
    EstateHandle,
    Arc<dyn persistence_kit::storage::Storage>,
    crate::Grant,
) {
    use persistence_kit::inmemory::InMemoryStorage;
    let (mut coord, h) = open_one();
    let storage: Arc<dyn persistence_kit::storage::Storage> =
        Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    coord.set_grant_store(h, GrantStore::new(Arc::clone(&storage)).expect("grant store"));
    let options = crate::GrantOptions {
        grantee_estate_id: uuid::Uuid::new_v4(),
        scope: crate::GrantScope::WholeEstate,
        custody_mode: crate::CustodyMode::Mediated,
        lifetime: crate::GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: crate::ReSharePermission::None,
    };
    let grant = coord
        .issue_grant(&h, options, 1_780_272_000.0)
        .expect("issue")
        .grant;
    (coord, h, storage, grant)
}

fn revoke_first_id_pred(id: uuid::Uuid) -> persistence_kit::predicate::StoragePredicate {
    persistence_kit::predicate::StoragePredicate::Eq(
        persistence_kit::types::Column::new("grants", "id"),
        persistence_kit::types::TypedValue::Text(id.to_string()),
    )
}

fn revoke_first_raw(
    storage: &Arc<dyn persistence_kit::storage::Storage>,
    id: uuid::Uuid,
    column: &str,
) -> Option<persistence_kit::types::TypedValue> {
    storage
        .row_store()
        .query("grants", Some(&revoke_first_id_pred(id)), &[], None, None)
        .expect("raw read")
        .into_iter()
        .next()
        .expect("row")
        .get(column)
        .cloned()
}

fn revoke_first_set(
    storage: &Arc<dyn persistence_kit::storage::Storage>,
    id: uuid::Uuid,
    column: &str,
    value: persistence_kit::types::TypedValue,
) {
    let mut values = std::collections::BTreeMap::new();
    values.insert(column.to_string(), value);
    storage
        .row_store()
        .update("grants", values, &revoke_first_id_pred(id))
        .expect("raw update");
}

#[test]
fn revoke_first_unreadable_scope_is_revoked_and_stays_revoked_after_repair() {
    let (mut coord, h, storage, grant) = revoke_first_issue_one();
    assert!(coord.scope_vault(&h).unwrap().holds_scope_key(grant.id));

    // Make the scope column unreadable: the stored text is not JSON.
    let good_scope = revoke_first_raw(&storage, grant.id, "scope_json").expect("scope");
    revoke_first_set(&storage, grant.id, "scope_json", persistence_kit::types::TypedValue::Text("not json".into()));
    assert!(coord.grant_store(&h).unwrap().get(grant.id).is_err(), "precondition: the grant does not read");

    coord.revoke_grant(&h, grant.id, 1_780_272_001.0).expect("revoke must succeed");

    // revoked_at is written, the scope key is gone.
    assert_eq!(
        revoke_first_raw(&storage, grant.id, "revoked_at"),
        Some(persistence_kit::types::TypedValue::Timestamp(1_780_272_001_000))
    );
    assert!(!coord.scope_vault(&h).unwrap().holds_scope_key(grant.id));

    // The audit entry names the grant and says its details were unreadable.
    let log = coord.audit_log(&h).expect("audit log");
    let revoked: Vec<_> = log
        .ordered_entries()
        .into_iter()
        .filter(|e| e.verb == crate::audit::UnifiedAuditVerb::GrantRevoked)
        .collect();
    assert_eq!(revoked.len(), 1);
    assert_eq!(revoked[0].row_id, crate::audit::EntryUUID(grant.id.as_u128().to_be_bytes()));
    assert_eq!(revoked[0].field_path, EstateCoordinator::UNREADABLE_GRANT_CUSTODY_TOKEN);

    // Repair the column: the grant reads again, revoked, and is not active.
    revoke_first_set(&storage, grant.id, "scope_json", good_scope);
    let store = coord.grant_store(&h).unwrap();
    let repaired = store.get(grant.id).expect("reads after repair").expect("present");
    assert_eq!(repaired.revoked_at, Some(1_780_272_001.0));
    assert!(!store.active_grants().expect("active").iter().any(|g| g.id == grant.id));
}

#[test]
fn revoke_first_missing_id_is_grant_not_found_and_writes_nothing() {
    let (mut coord, h, _storage, _grant) = revoke_first_issue_one();
    let missing = uuid::Uuid::new_v4();
    match coord.revoke_grant(&h, missing, 1_780_272_001.0) {
        Err(GrantError::GrantNotFound(id)) => assert_eq!(id, missing),
        other => panic!("expected GrantNotFound, got {other:?}"),
    }
    let log = coord.audit_log(&h).expect("audit log");
    assert!(!log
        .ordered_entries()
        .iter()
        .any(|e| e.verb == crate::audit::UnifiedAuditVerb::GrantRevoked));
}

#[test]
fn revoke_first_revoking_twice_keeps_the_first_revoked_at() {
    let (mut coord, h, storage, grant) = revoke_first_issue_one();
    coord.revoke_grant(&h, grant.id, 1_780_272_001.0).expect("first");
    coord.revoke_grant(&h, grant.id, 1_780_272_060.0).expect("second");
    assert_eq!(
        revoke_first_raw(&storage, grant.id, "revoked_at"),
        Some(persistence_kit::types::TypedValue::Timestamp(1_780_272_001_000))
    );
    // One revocation, one audit entry: the second call records nothing.
    let log = coord.audit_log(&h).expect("audit log");
    assert_eq!(
        log.ordered_entries()
            .iter()
            .filter(|e| e.verb == crate::audit::UnifiedAuditVerb::GrantRevoked)
            .count(),
        1
    );
}
