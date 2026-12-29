//! `open_inmemory_estate`: the in-memory estate-level open body.

use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use genius_locus_kit::NewEstateDatabase;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use uuid::Uuid;

use super::{
    describe_admission_refusal, lock_coordinator, seed_wings_non_fatal, wire_inmemory_semantic_recall, wire_or_close,
    EstateOpening, EstateStorageBackend, OpenEstate, DEFAULT_OWNER,
};

/// Opens one new in-memory estate in `coord` over `store`: admission, the
/// default encoder, the semantic recall lanes (spending `new_database`, the
/// classifier's token for `store`'s storage, on its current layout) and (when
/// `opening` asks) the charter wings.
pub(super) fn open_inmemory_estate(
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    store: Arc<dyn DrawerStore>,
    new_database: NewEstateDatabase,
    opening: EstateOpening,
) -> Result<OpenEstate, String> {
    let estate_id = Uuid::new_v4();
    let handle = lock_coordinator(coord)?
        .open_with_federation(
            Arc::clone(&store), OwnerCredentials::new(DEFAULT_OWNER), 0, 100, opening.federate)
        .map_err(|e| format!("aria-mcp: cannot open the in-memory estate: {}", describe_admission_refusal(&e)))?;
    wire_or_close(coord, &handle, || {
        // A fresh in-memory estate is born with the span encoder as its default
        // recall stage; written before wiring so this open activates it.
        lock_coordinator(coord)?
            .provision_default_encoder_if_absent(&handle)
            .map_err(|e| format!("aria-mcp: default encoder provisioning failed (in-memory): {e:?}"))?;
        // Wire semantic recall lanes on a second InMemoryStorage handle.
        wire_inmemory_semantic_recall(&handle, coord, new_database)
            .map_err(|e| format!("aria-mcp: cannot wire semantic recall for the in-memory estate: {e}"))
    })?;
    if opening.seed_charters {
        // Idempotently seed the seven default wings. Non-fatal: seeding
        // failure logs and continues — the estate is open and functional.
        // Seeding runs for a registered estate only: a transient estate, and
        // `--in-memory` always serves one, holds exactly what was imported
        // into it, so a RAM benchmark arm measures a pool with no charter
        // drawers in it.
        seed_wings_non_fatal(coord, &handle, "in-memory", None);
    }
    Ok(OpenEstate {
        coord: Arc::clone(coord),
        handle,
        estate_name: estate_id.to_string(),
        estate_id,
        store,
        backend: EstateStorageBackend::InMemory,
    })
}
