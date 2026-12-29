//! The frozen legacy CorpusKit v3 layout and the closed legacy schema image built from it.

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

use std::sync::OnceLock;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::{IndexDeclaration, SchemaDeclaration, TableDeclaration};

use super::support::NOW;

/// Frozen shipped CorpusKit v3, the layout the GLK retirement must retire (R-322 items 1 and 6).
/// The live BundleStore is v5; v4 belongs to GLK's retired layout, so using the live declaration
/// would skip the v3-to-v4 retirement. Full-width clock columns belong to v5, not v3.
/// Its columns are the v5 `chunks` and `corpus_metadata` columns of `CorpusKit/rust/src/bundle_store.rs`
/// without the full-width clock columns; this literal has no migrations and stays independent of
/// the live schema.
pub(super) fn frozen_corpus_kit_v3_declaration() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKit",
        3,
        vec![
            TableDeclaration::new(
                "chunks",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("source_id"),
                    ColumnDeclaration::int("start_offset"),
                    ColumnDeclaration::int("length"),
                    ColumnDeclaration::text("text"),
                    ColumnDeclaration::hlc("hlc"),
                    ColumnDeclaration::json("metadata"),
                    ColumnDeclaration::timestamp("created_at"),
                    ColumnDeclaration::json("ext").nullable(),
                    ColumnDeclaration::blob("content_hash").nullable(),
                ],
                vec!["id".to_string()],
            )
            .hashable(),
            TableDeclaration::new(
                "corpus_metadata",
                vec![
                    ColumnDeclaration::text("source_id"),
                    ColumnDeclaration::blob("merkle_root").nullable(),
                ],
                vec!["source_id".to_string()],
            ),
        ],
    )
    .with_indices(vec![
        IndexDeclaration::new("idx_chunks_source", "chunks", vec!["source_id".to_string()]),
        IndexDeclaration::new("idx_chunks_hlc", "chunks", vec!["hlc".to_string()]),
    ])
}

/// Build the common legacy SQLite layout once at runtime. Keeping the closed
/// file's bytes, rather than a live connection or temp path, lets each test
/// copy it without sharing writes or leaving a process-lifetime scratch file.
pub(super) fn legacy_schema_image() -> &'static [u8] {
    static IMAGE: OnceLock<Vec<u8>> = OnceLock::new();
    IMAGE.get_or_init(|| {
        let scratch = scratch::ScratchDir::new("scm-template");
        let path = scratch.join("estate.sqlite");
        {
            let store = SqliteDrawerStore::from_path(path.to_string_lossy().as_ref(), NOW, None, 5.0)
                .expect("template drawer store");
            let storage = store.storage().expect("template storage");
            storage.migrate(&frozen_corpus_kit_v3_declaration()).expect("template legacy schema");
            storage.migrate(&synapsekit::VectorStore::schema_declaration()).expect("template vectors schema");
        }
        // The last connection has dropped, so SQLite has checkpointed the WAL.
        std::fs::read(path).expect("read closed legacy template")
    })
}
