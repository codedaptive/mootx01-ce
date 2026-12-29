// codechi:test rit
//! A refused default-encoder write leaves no stamp on the source or the
//! backing, on one physical estate or two.
//! Past 150 lines: its four tests and the four helpers only they use.

use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::coordinator::{
    EstateKind, EstateLifetime, EstateProvisionParams, GeniusLocusKitError,
};
use genius_locus_kit::estate_database_classifier::sqlite_file;
use genius_locus_kit::{EstateCoordinator, NewEstateDatabase};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::Storage;
use rusqlite::OpenFlags;

use super::super::support::{new_sqlite_backing, DB, FORMAT_TABLE, NOW};
use super::{models, owner, params};
use crate::scratch::ScratchDir;

/// The parameters for the SQLite estates below, with ephemeral identity
/// custody. Durable custody on a non-in-memory store needs an identity
/// folder, which these tests do not supply. Ephemeral is the lifetime the
/// coordinator documents for SQLite test loops. The lifetime only selects
/// the identity posture, so the default-encoder step is the same.
fn ephemeral_params(kind: EstateKind) -> EstateProvisionParams {
    EstateProvisionParams { lifetime: EstateLifetime::Ephemeral, ..params(kind) }
}

/// The message the failure seam raises. The coordinator's error reason
/// carries it, so a refusal that names it came from the seam.
const ABORT_MARKER: &str = "B1_embedding_provider_write";

/// A SQLite-backed source estate in `dir`. The classifier's token is taken
/// on the absent file first; opening the drawer store then creates the
/// manifest table with its defaults. It carries no format stamp and no
/// `embedding_provider` key. Returns the token, the store and the storage
/// it sits on; the coordinator reads that storage for stamps.
fn sqlite_source(dir: &Path) -> (NewEstateDatabase, Arc<dyn DrawerStore>, Arc<dyn Storage>) {
    let new_database = sqlite_file(&dir.join(DB))
        .expect("classify the estate path")
        .expect("an absent estate file is new");
    let path = dir.join(DB).display().to_string();
    let store = SqliteDrawerStore::from_path(&path, NOW, None, 5.0)
        .expect("open the SQLite drawer store");
    let storage = store
        .storage()
        .expect("a SQLite drawer store exposes its storage");
    (new_database, Arc::new(store) as Arc<dyn DrawerStore>, storage)
}

/// Installs the failure seam on the estate in `dir`: a trigger that aborts
/// an insert of the `embedding_provider` manifest key and nothing else.
/// Install it once the manifest table exists. Provisioning writes that key
/// only in its default-encoder step, so the abort lands in that step.
fn abort_embedding_provider_writes(dir: &Path) {
    let conn = persistence_kit::encryption::sqlite_open_v2(
        dir.join(DB),
        OpenFlags::SQLITE_OPEN_READ_WRITE,
    )
    .expect("SQLite initialisation refused")
    .expect("open the raw estate");
    conn.execute_batch(&format!(
        "CREATE TRIGGER abort_embedding_provider_write BEFORE INSERT ON manifest \
         WHEN NEW.key = 'embedding_provider' \
         BEGIN SELECT RAISE(ABORT, '{ABORT_MARKER}'); END;"
    ))
    .expect("install the embedding_provider abort trigger");
}

fn assert_encoder_write_failure(
    coord: &EstateCoordinator,
    outcome: Result<(), GeniusLocusKitError>,
    storages: &[&dyn Storage],
) {
    match outcome {
        Err(GeniusLocusKitError::UnderlyingEstateFailure { reason }) => {
            assert!(
                reason.starts_with("default encoder provisioning failed:"),
                "the refusal must come from the default-encoder step, got {reason}"
            );
            assert!(
                reason.contains(ABORT_MARKER),
                "the refusal must carry the seam's marker, got {reason}"
            );
        }
        other => panic!("expected the default-encoder write failure, got {other:?}"),
    }
    assert_eq!(coord.open_estate_count(), 0, "a refused encoder write closes the estate");
    for storage in storages {
        if storage.table_exists(FORMAT_TABLE).expect("check format table") {
            assert_eq!(storage.row_store().count(FORMAT_TABLE, None).expect("count format rows"), 0,
                "a refused encoder write must leave no format row");
        }
    }
}

/// Glk on one physical estate: the source and the backing are the same
/// storage. The encoder write is refused, so the estate carries no format
/// stamp. Stamping before the encoder step would leave one behind.
#[test]
fn encoder_write_failure_glk_same_physical_leaves_no_stamp() {
    let scratch = ScratchDir::new("format-encoder-fail-glk-same");
    let (new_database, store, storage) = sqlite_source(scratch.path());
    abort_embedding_provider_writes(scratch.path());
    let mut coord = EstateCoordinator::new();
    let outcome = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            None,
            owner(),
            ephemeral_params(EstateKind::Glk),
            models(),
        )
        .map(|_| ());
    assert_encoder_write_failure(&coord, outcome, &[storage.as_ref()]);
}

/// Glk on two physical estates: the source and a separate SQLite backing.
/// The encoder write is refused, so neither estate carries a format stamp.
#[test]
fn encoder_write_failure_glk_separate_physical_leaves_no_stamps() {
    let source_scratch = ScratchDir::new("format-encoder-fail-glk-source");
    let backing_scratch = ScratchDir::new("format-encoder-fail-glk-backing");
    let (new_database, store, storage) = sqlite_source(source_scratch.path());
    abort_embedding_provider_writes(source_scratch.path());
    let (new_backing, backing) = new_sqlite_backing(backing_scratch.path());
    let mut coord = EstateCoordinator::new();
    let outcome = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            Some(new_backing),
            owner(),
            ephemeral_params(EstateKind::Glk),
            models(),
        )
        .map(|_| ());
    assert_encoder_write_failure(&coord, outcome, &[storage.as_ref(), backing.as_ref()]);
}

/// CorpusOnly on one physical estate. Same oracle as the Glk case.
#[test]
fn encoder_write_failure_corpus_only_same_physical_leaves_no_stamp() {
    let scratch = ScratchDir::new("format-encoder-fail-corpus-same");
    let (new_database, store, storage) = sqlite_source(scratch.path());
    abort_embedding_provider_writes(scratch.path());
    let mut coord = EstateCoordinator::new();
    let outcome = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            None,
            owner(),
            ephemeral_params(EstateKind::CorpusOnly),
            models(),
        )
        .map(|_| ());
    assert_encoder_write_failure(&coord, outcome, &[storage.as_ref()]);
}

/// CorpusOnly on two physical estates. Same oracle as the Glk case.
#[test]
fn encoder_write_failure_corpus_only_separate_physical_leaves_no_stamps() {
    let source_scratch = ScratchDir::new("format-encoder-fail-corpus-source");
    let backing_scratch = ScratchDir::new("format-encoder-fail-corpus-backing");
    let (new_database, store, storage) = sqlite_source(source_scratch.path());
    abort_embedding_provider_writes(source_scratch.path());
    let (new_backing, backing) = new_sqlite_backing(backing_scratch.path());
    let mut coord = EstateCoordinator::new();
    let outcome = coord
        .provision(
            new_database,
            store,
            Arc::clone(&storage),
            Some(new_backing),
            owner(),
            ephemeral_params(EstateKind::CorpusOnly),
            models(),
        )
        .map(|_| ());
    assert_encoder_write_failure(&coord, outcome, &[storage.as_ref(), backing.as_ref()]);
}
