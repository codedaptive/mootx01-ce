use std::sync::Arc;

use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainReport;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::EstateEncryptionConfig;
use uuid::Uuid;

use super::{
    classify_sqlite_estate, describe_admission_refusal, lock_coordinator, open_sqlite_store, seed_wings_non_fatal,
    wire_or_close, wire_sqlite_semantic_recall, EstateOpening, EstateStorageBackend, OpenEstate,
};

pub(super) fn open_sqlite_estate(
    coord: &Arc<std::sync::Mutex<EstateCoordinator>>,
    path: &str,
    owner: &str,
    opening: EstateOpening,
    encryption_config: EstateEncryptionConfig,
    offline_upgrade: bool,
    now_millis: i64,
) -> Result<(OpenEstate, MigrationChainReport, bool), String> {
    let frozen = crate::estate_posture::EstatePosture::from_process_environment().is_frozen();
    // This startup policy belongs to the selected v2 surface — the only
    // surface a running server opens through; there are no v1 opens.
    let preserve_v2_frozen_configuration = frozen;
    let new_database = classify_sqlite_estate(path, frozen, offline_upgrade)?;
    let first_run = new_database.is_some();
    let store = open_sqlite_store(
        path, now_millis, opening.install_key_backup.clone(), opening.residency_hint, encryption_config, frozen)?;
    let estate_id = {
        let manifest = store
            .read_manifest()
            .map_err(|e| format!("aria-mcp: cannot read estate manifest from {path:?}: {e}"))?;
        Uuid::parse_str(&manifest.estate_uuid).map_err(|e| {
            format!("aria-mcp: manifest estate_uuid is not a valid UUID at {path:?}: {e}")
        })?
    };
    // A registered estate federates (its identity is minted on first open);
    // a transient or maintenance open never mints one.
    let handle = lock_coordinator(coord)?
        .open_with_policy(Arc::clone(&store), OwnerCredentials::new(owner), 0, 100, opening.federate, frozen)
        .map_err(|e| format!("aria-mcp: cannot open SQLite estate at {path:?}: {}", describe_admission_refusal(&e)))?;

    let chain_report = wire_or_close(coord, &handle, || {
        // Semantic recall wiring (SQLite branch only).
        //
        // `coord.open` admits the estate and issues the handle, but it does NOT
        // register a Corpus or VectorStore — so on a bare open the BM25 + vector
        // recall lanes are DARK and `moot_memory_search` degrades to LocusKit
        // row recall. Build a Corpus (BM25 + internal vectors) and a VectorStore
        // after open, both using the SAME already-open, already-keyed storage
        // connection as the DrawerStore.
        //
        // Sharing one storage instance (rather than opening a second SqliteStorage
        // handle) ensures the encryption key is already applied — the DrawerStore's
        // SqliteStorage received PRAGMA key at construction. A second independent
        // handle opening the same encrypted WAL-mode file must also call PRAGMA key;
        // on Windows ARM the SQLCipher build did not reliably propagate the key to
        // a second connection, producing NOTADB on storage.migrate() in Corpus::open_many.
        // Sharing the DrawerStore's storage eliminates the second connection entirely.
        //
        // Table namespaces remain disjoint: LocusKit owns drawers/tunnels/kg_facts;
        // CorpusKit/SynapseKit own chunks/vectors. On a live estate, WAL serialises
        // all writes through the single shared connection handle.
        //
        // Embedding model: deterministic, so results reproduce exactly and no CoreML
        // is required.
        let shared_storage = store.storage().ok_or_else(|| {
            format!("aria-mcp: SqliteDrawerStore at {path:?} did not expose its backing Storage — cannot wire semantic recall")
        })?;
        // A new SQLite database (`sqlite_file` minted a token before this open)
        // is born with the span encoder as its default recall stage; written
        // before wiring so this open activates it. Existing estates get the key
        // from `mootx01 upgrade`, never from a serve open.
        if first_run {
            lock_coordinator(coord)?
                .provision_default_encoder_if_absent(&handle)
                .map_err(|e| format!("aria-mcp: default encoder provisioning failed for {path:?}: {e:?}"))?;
        }
        wire_sqlite_semantic_recall(
            path, shared_storage, &handle, coord, preserve_v2_frozen_configuration, new_database, now_millis)
            .map_err(|e| format!("aria-mcp: cannot wire semantic recall for {path:?}: {e}"))
    })?;
    if opening.seed_charters && !frozen {
        // Idempotently seed the seven default wings. Non-fatal: seeding
        // failure logs and continues — the estate is open and functional.
        // Seeding runs for a registered estate only: a transient estate holds
        // exactly what was imported into it, and a maintenance open
        // (`mootx01 upgrade`) creates nothing.
        seed_wings_non_fatal(coord, &handle, path, None);
    }
    Ok((
        OpenEstate {
            coord: Arc::clone(coord),
            handle,
            estate_name: estate_id.to_string(),
            estate_id,
            store,
            backend: EstateStorageBackend::Sqlite,
        },
        chain_report,
        first_run,
    ))
}
