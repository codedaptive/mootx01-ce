use std::sync::Arc;

use locus_kit::{
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate::Estate,
    estate_types::OwnerCredentials,
};
use persistence_kit::{inmemory::InMemoryStorage, replication::{self, ReplicationError}, storage::Storage};
use crate::audit::EntryUUID;
use crate::estate_format::open_refusal_text;
use crate::matrix::MatrixTier;
use super::{
    feed_audit_log_from_estate, feed_synthetic_audit_entries, open_estate_layout, replication_schema,
    HydrateError, HydratedEstate,
};
/// Hydrate a fresh in-memory estate from a durable storage, returning the
/// opened `HydratedEstate`.
///
/// Registration with the coordinator is `EstateCoordinator::open_hydrating`.
///
/// # Arguments
///
/// - `in_memory`: A freshly-created `InMemoryStorage` (not yet opened).
/// - `durable`:   An already-open durable storage (SQLite or equivalent).
/// - `owner`:     Owner credentials forwarded to `Estate::open`.
/// - `now`:       Epoch milliseconds. Passed to `InMemoryDrawerStore::with_storage`,
///                which stamps the v1 manifest defaults (`created_at`,
///                `last_modified`) and seeds the HLC generator's physical time.
///
/// # Errors
///
/// - `HydrateError::Replication` if the schema gate fails or a storage error occurs.
/// - `HydrateError::Estate` if `Estate::open` fails.
/// - `HydrateError::AuditFeed` if audit-trail reading fails.
pub fn open_hydrating(
    in_memory: Arc<InMemoryStorage>,
    durable: &dyn Storage,
    owner: OwnerCredentials,
    now: i64,
) -> Result<HydratedEstate, HydrateError> {
    open_estate_layout(in_memory.as_ref())
        .map_err(|e| HydrateError::Replication(open_refusal_text(&e)))?;
    open_estate_layout(durable)
        .map_err(|e| HydrateError::Replication(open_refusal_text(&e)))?;
    replication::hydrate(in_memory.as_ref(), durable, &replication_schema())
        .map_err(|error| HydrateError::Replication(match error {
            ReplicationError::StorageFailure { detail } => format!("storageFailure(detail: {detail})"),
            ReplicationError::SchemaMismatch { source_version, destination_version, kit_id } => format!(
                "schemaMismatch(sourceVersion: {source_version}, destinationVersion: {destination_version}, kitID: {kit_id})"
            ),
        }))?;

    let storage: Arc<dyn Storage> = in_memory.clone();
    let store = InMemoryDrawerStore::with_storage(in_memory, now, None)
        .map_err(|e| HydrateError::Estate(e.to_string()))?;
    let store_arc: Arc<dyn DrawerStore> = Arc::new(store);
    store_arc.install_fact_derivation_acceptance_source(Some(Arc::new(
        crate::glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource::new(Arc::clone(&storage)))));
    let estate = Estate::open(Arc::clone(&store_arc), owner)
        .map_err(|e| HydrateError::Estate(e.to_string()))?;

    let mut unified_log = feed_audit_log_from_estate(&estate)
        .map_err(|e| HydrateError::AuditFeed(e.to_string()))?;

    feed_synthetic_audit_entries(storage.as_ref(), &mut unified_log)
        .map_err(|e| HydrateError::AuditFeed(e.to_string()))?;

    let event_times: std::collections::HashMap<EntryUUID, i64> = estate
        .all_drawers()
        .map_err(|e| HydrateError::AuditFeed(e.to_string()))?
        .iter()
        .filter_map(|d| {
            uuid::Uuid::parse_str(&d.id)
                .ok()
                .map(|u| (EntryUUID(u.as_u128().to_be_bytes()), d.event_time))
        })
        .collect();
    let matrix_tier = MatrixTier::full_rebuild(&unified_log, &event_times);

    Ok(HydratedEstate {
        estate,
        recall_store: store_arc,
        unified_log,
        matrix_tier,
        storage,
    })
}
