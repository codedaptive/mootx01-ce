//! The legacy estate fixture: a SQLite estate with captured drawers overlaid by the legacy
//! copy lane, and a copy of a closed one.
//! Past 150 lines: `make_legacy_estate_with_owner` is one 138-line builder, moved whole.

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use corpus_kit::Chunk;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{Storage, TypedValue};
use substrate_types::hlc::HLC;

use super::legacy_layout::{frozen_corpus_kit_v3_declaration, legacy_schema_image};
use super::support::{reopen_sqlite_estate, NOW};

fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "scm",
        LatticeAnchor::udc("004"),
        "scm-test",
        "scm-v1",
    )
}

pub(super) struct LegacyEstate {
    pub(super) coord: EstateCoordinator,
    pub(super) handle: genius_locus_kit::handle::EstateHandle,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) drawer_ids: Vec<String>,
    pub(super) path: PathBuf,
    /// The directory holding `path` and its sidecars; declared last so it
    /// drops after the coordinator and storage, pass or panic.
    pub(super) scratch: scratch::ScratchDir,
}

pub(super) fn make_legacy_estate(
    contents: &[&str],
    include_orphan: bool,
    seed_protected: bool,
) -> LegacyEstate {
    make_legacy_estate_with_owner(contents, include_orphan, seed_protected, true)
}

/// Copy a closed, populated legacy fixture without repeating its captures.
pub(super) fn copy_legacy_estate(template: &Path, drawer_ids: &[String]) -> LegacyEstate {
    let scratch = scratch::ScratchDir::new("scm-copy");
    let path = scratch.join("estate.sqlite");
    std::fs::copy(template, &path).expect("copy closed legacy estate");
    let (coord, handle, storage) = reopen_sqlite_estate(&path);
    LegacyEstate { coord, handle, storage, drawer_ids: drawer_ids.to_vec(), path, scratch }
}

/// `owner_schema` false leaves the removed-sources owner undeclared, so the
/// estate has neither the `removed_sources` table nor its ledger row.
pub(super) fn make_legacy_estate_with_owner(
    contents: &[&str],
    include_orphan: bool,
    seed_protected: bool,
    owner_schema: bool,
) -> LegacyEstate {
    // SQLite-backed because the BM25 postings are estate tables: a
    // verification engine built after the migration reopens the estate file
    // and reads the rebuilt postings.
    let mut coord = EstateCoordinator::new();
    let scratch = scratch::ScratchDir::new("scm");
    let path = scratch.join("estate.sqlite");
    std::fs::write(&path, legacy_schema_image()).expect("copy legacy schema image");
    let sqlite_store =
        SqliteDrawerStore::from_path(path.to_string_lossy().as_ref(), NOW, None, 5.0)
            .expect("SqliteDrawerStore::from_path");
    let store: Arc<dyn DrawerStore> = Arc::new(sqlite_store);
    let storage: Arc<dyn Storage> = store.storage().expect("sqlite store exposes storage");
    let handle = coord
        .open(store, OwnerCredentials::new("scm-owner"), 0, 100)
        .expect("open");

    let mut drawer_ids = Vec::new();
    for content in contents {
        let drawer = coord
            .capture(&handle, cap_frame(content), NOW)
            .expect("capture");
        drawer_ids.push(drawer.id);
    }

    // Overlay the legacy copy lane.
    storage
        .migrate(&frozen_corpus_kit_v3_declaration())
        .expect("legacy chunks schema");
    if owner_schema {
        storage
            .migrate(&corpus_kit::removed_source_store::RemovedSourceStore::schema_declaration())
            .expect("legacy removed_sources schema");
    }
    storage
        .migrate(&synapsekit::VectorStore::schema_declaration())
        .expect("vectors schema");
    let row_store = storage.row_store();
    for (index, content) in contents.iter().enumerate() {
        let chunk_id = Chunk::derive_id(&drawer_ids[index], 0, content);
        let mut chunk: BTreeMap<String, TypedValue> = BTreeMap::new();
        chunk.insert("id".into(), TypedValue::Uuid(chunk_id));
        chunk.insert(
            "source_id".into(),
            TypedValue::Text(drawer_ids[index].clone()),
        );
        chunk.insert("start_offset".into(), TypedValue::Int(0));
        chunk.insert("length".into(), TypedValue::Int(content.len() as i64));
        chunk.insert("text".into(), TypedValue::Text(content.to_string()));
        chunk.insert(
            "hlc".into(),
            TypedValue::Hlc(HLC {
                physical_time: (index + 1) as i64,
                logical_count: 0,
                node_id: 1,
            }),
        );
        chunk.insert("metadata".into(), TypedValue::Json(b"{}".to_vec()));
        chunk.insert("created_at".into(), TypedValue::Timestamp(NOW));
        chunk.insert("ext".into(), TypedValue::Null);
        row_store.insert("chunks", chunk).expect("insert chunk");

        let mut vector: BTreeMap<String, TypedValue> = BTreeMap::new();
        vector.insert("id".into(), TypedValue::Uuid(uuid::Uuid::new_v4()));
        vector.insert(
            "item_id".into(),
            TypedValue::Text(chunk_id.to_string().to_uppercase()),
        );
        vector.insert("vector_index".into(), TypedValue::Int(0));
        vector.insert(
            "model_id".into(),
            TypedValue::Text("corpus-deterministic-v1".into()),
        );
        vector.insert("model_version".into(), TypedValue::Text("1.0.0".into()));
        vector.insert("kind".into(), TypedValue::Int(0));
        vector.insert("dim".into(), TypedValue::Int(256));
        vector.insert(
            "payload".into(),
            TypedValue::Blob(vec![(index + 1) as u8; 32]),
        );
        vector.insert("scale".into(), TypedValue::Null);
        vector.insert("filed_at".into(), TypedValue::Timestamp(NOW));
        row_store.insert("vectors", vector).expect("insert vector");
    }
    if include_orphan {
        let orphan_id = Chunk::derive_id("ghost-drawer", 0, "orphaned text");
        let mut chunk: BTreeMap<String, TypedValue> = BTreeMap::new();
        chunk.insert("id".into(), TypedValue::Uuid(orphan_id));
        chunk.insert("source_id".into(), TypedValue::Text("ghost-drawer".into()));
        chunk.insert("start_offset".into(), TypedValue::Int(0));
        chunk.insert("length".into(), TypedValue::Int(13));
        chunk.insert("text".into(), TypedValue::Text("orphaned text".into()));
        chunk.insert(
            "hlc".into(),
            TypedValue::Hlc(HLC {
                physical_time: 99,
                logical_count: 0,
                node_id: 1,
            }),
        );
        chunk.insert("metadata".into(), TypedValue::Json(b"{}".to_vec()));
        chunk.insert("created_at".into(), TypedValue::Timestamp(NOW));
        chunk.insert("ext".into(), TypedValue::Null);
        row_store.insert("chunks", chunk).expect("insert orphan");
    }
    if seed_protected {
        let mut vector: BTreeMap<String, TypedValue> = BTreeMap::new();
        vector.insert("id".into(), TypedValue::Uuid(uuid::Uuid::new_v4()));
        vector.insert("item_id".into(), TypedValue::Text(drawer_ids[0].clone()));
        vector.insert("vector_index".into(), TypedValue::Int(0));
        vector.insert(
            "model_id".into(),
            TypedValue::Text("unrelated-lane-v1".into()),
        );
        vector.insert("model_version".into(), TypedValue::Text("1.0.0".into()));
        vector.insert("kind".into(), TypedValue::Int(0));
        vector.insert("dim".into(), TypedValue::Int(256));
        vector.insert("payload".into(), TypedValue::Blob(vec![0xEE; 32]));
        vector.insert("scale".into(), TypedValue::Null);
        vector.insert("filed_at".into(), TypedValue::Timestamp(NOW));
        row_store
            .insert("vectors", vector)
            .expect("insert protected");
    }
    LegacyEstate {
        coord,
        handle,
        storage,
        drawer_ids,
        path,
        scratch,
    }
}
