// codechi:test rit
//! Literal schema comparisons for the corpus lane and standalone BundleStore.
//!
//! The v2 chunks and v3 vectors declarations pin the v7-era lane's structural
//! differences from the live layout. The BundleStore v3 literal pins the
//! packed-HLC layout against the live full-width stamp columns.
//! These literals must not track changes to the live declarations.

use corpus_kit::BundleStore;
use persistence_kit::layout_signature::layout_signature_text;
use persistence_kit::{ColumnDeclaration, IndexDeclaration, SchemaDeclaration, TableDeclaration};
use synapsekit::VectorStore;

/// CorpusKit BundleStore schema as of v2 (pre content-hash, pre
/// corpus_metadata). Literal, frozen.
fn legacy_chunks_declaration() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKit",
        2,
        vec![TableDeclaration::new(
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
            ],
            vec!["id".to_string()],
        )],
    )
    .with_indices(vec![
        IndexDeclaration::new("idx_chunks_source", "chunks", vec!["source_id".to_string()]),
        IndexDeclaration::new("idx_chunks_hlc", "chunks", vec!["hlc".to_string()]),
    ])
}

/// CorpusKit BundleStore schema as of v3: the packed-hlc chunks table with `content_hash`
/// (hashable) for hash-on-write, plus the `corpus_metadata` table, and no full-width stamp
/// columns. A v3 standalone store holds this layout, so it is written out here and never read
/// from `BundleStore::schema_declaration()`. Literal, frozen.
pub(crate) fn legacy_bundle_store_v3_declaration() -> SchemaDeclaration {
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

/// SynapseKit schema as of v3 (pre idx_vectors_filed_at_item). Literal, frozen.
fn legacy_vectors_declaration() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "SynapseKit",
        3,
        vec![TableDeclaration::new(
            "vectors",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("item_id"),
                ColumnDeclaration::int("vector_index"),
                ColumnDeclaration::text("model_id"),
                ColumnDeclaration::text("model_version"),
                ColumnDeclaration::int("kind"),
                ColumnDeclaration::int("dim"),
                ColumnDeclaration::blob("payload"),
                ColumnDeclaration::float("scale").nullable(),
                ColumnDeclaration::timestamp("filed_at"),
                ColumnDeclaration::json("ext").nullable(),
            ],
            vec!["id".to_string()],
        )
        .with_unique_constraints(vec![vec![
            "item_id".to_string(),
            "vector_index".to_string(),
            "model_id".to_string(),
        ]])],
    )
    .with_indices(vec![
        IndexDeclaration::new("idx_vectors_item", "vectors", vec!["item_id".to_string()]),
        IndexDeclaration::new(
            "idx_vectors_model_item",
            "vectors",
            vec!["model_id".to_string(), "item_id".to_string()],
        ),
    ])
}

/// The combined v7-era corpus-lane declaration, compared with the live layout.
fn legacy_corpus_lane_declaration() -> SchemaDeclaration {
    let chunks = legacy_chunks_declaration();
    let vectors = legacy_vectors_declaration();
    let mut tables = chunks.tables.clone();
    tables.extend(vectors.tables.clone());
    let mut indices = chunks.indices.clone();
    indices.extend(vectors.indices.clone());
    SchemaDeclaration {
        kit_id: "LegacyCorpusLane".to_string(),
        version: chunks.version + vectors.version,
        tables,
        indices,
        migrations: vec![],
    }
}

/// The current corpus-lane declaration, from the LIVE
/// declarations — the comparison target for detection tests.
fn current_corpus_lane_declaration() -> SchemaDeclaration {
    let chunks = BundleStore::schema_declaration();
    let vectors = VectorStore::schema_declaration();
    let mut tables = chunks.tables.clone();
    tables.extend(vectors.tables.clone());
    let mut indices = chunks.indices.clone();
    indices.extend(vectors.indices.clone());
    SchemaDeclaration {
        kit_id: "CurrentCorpusLane".to_string(),
        version: chunks.version + vectors.version,
        tables,
        indices,
        migrations: vec![],
    }
}

#[test]
fn legacy_layout_is_distinguishable_from_current_layout() {
    let legacy = layout_signature_text(&legacy_corpus_lane_declaration());
    let current = layout_signature_text(&current_corpus_lane_declaration());
    assert_ne!(legacy, current);

    // The distinguishing marks: v3 BundleStore added
    // content_hash + corpus_metadata; SynapseKit v4 added the filed_at index.
    assert!(!legacy.contains("col=content_hash"));
    assert!(current.contains("col=content_hash"));
    assert!(!legacy.contains("table=corpus_metadata"));
    assert!(current.contains("table=corpus_metadata"));
    assert!(!legacy.contains("index=idx_vectors_filed_at_item"));
    assert!(current.contains("index=idx_vectors_filed_at_item"));
}

/// The v3 literal keeps the packed-hlc chunks layout that v3 standalone stores hold. The live
/// declaration carries the full-width stamp columns (NOT NULL integers) and orders
/// `idx_chunks_hlc` by them.
#[test]
fn legacy_v3_chunks_literal_keeps_the_packed_layout_and_live_declaration_has_full_width_stamps() {
    let legacy_v3 = layout_signature_text(&legacy_bundle_store_v3_declaration());
    assert!(legacy_v3.contains("col=content_hash"), "v3 has content_hash");
    assert!(legacy_v3.contains("table=corpus_metadata"), "v3 has corpus_metadata");
    assert!(!legacy_v3.contains("col=physical_time"), "v3 has no full-width physical_time");
    assert!(!legacy_v3.contains("col=logical_count"), "v3 has no full-width logical_count");
    assert!(!legacy_v3.contains("col=node_id"), "v3 has no full-width node_id");
    assert!(legacy_v3.contains("index=idx_chunks_hlc table=chunks cols=hlc unique=0"));

    let live = layout_signature_text(&BundleStore::schema_declaration());
    assert!(live.contains("col=physical_time type=int null=0"), "live chunks carry physical_time");
    assert!(live.contains("col=logical_count type=int null=0"), "live chunks carry logical_count");
    assert!(live.contains("col=node_id type=int null=0"), "live chunks carry node_id");
    assert!(
        live.contains("index=idx_chunks_hlc table=chunks cols=physical_time,logical_count,node_id,id unique=0"),
        "idx_chunks_hlc keeps its name and orders by the full-width stamp"
    );
}
