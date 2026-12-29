// Over 150 lines: one function body (schema_declaration, 386 lines with its docs); splitting it would change logic.
//! `VectorStore`: the `vectors` schema declaration and its migrations.

use super::*;

impl VectorStore {
    /// Schema declaration consumed by `Storage::open`, version 7. Multi-vector
    /// schema: UNIQUE(item_id, vector_index, model_id, generation).
    ///
    /// The nullable `.json` `ext` column holds per-row metadata that needs no
    /// migration: span rows store their span bounds and content version there,
    /// and `centroid_contributions` reads it; other rows write NULL.
    ///
    /// Index `idx_vectors_filed_at_item` covers (filed_at, item_id).
    /// Covers `recent_item_ids` ORDER BY filed_at DESC, item_id ASC so
    /// SQLite can do an ordered index scan rather than a full-table scan +
    /// filesort. Migrated onto existing estates by the v3→v4 migration.
    ///
    /// The `hnsw_graph` table is the schema home for the
    /// approximate float-lane NN index. The table is
    /// device-local derived state (never in ConvergenceKit sync manifests)
    /// and is rebuildable from the `vectors` table at any time.
    /// Columns: model_id TEXT, node_idx INTEGER, node_id TEXT,
    /// layer INTEGER, neighbours BLOB, generation INTEGER;
    /// PK=(model_id, node_idx, layer).
    pub fn schema_declaration() -> SchemaDeclaration {
        // v5 hnsw_graph table declaration — reused in the v4→v5 migration only.
        // The v6 declaration (with generation column) is the canonical table entry.
        let hnsw_graph_table_v5 = TableDeclaration::new(
            "hnsw_graph",
            vec![
                ColumnDeclaration::text("model_id"),
                ColumnDeclaration::int("node_idx"),
                ColumnDeclaration::text("node_id"),
                ColumnDeclaration::int("layer"),
                ColumnDeclaration::blob("neighbours"),
            ],
            vec![
                "model_id".to_string(),
                "node_idx".to_string(),
                "layer".to_string(),
            ],
        );
        // v6 hnsw_graph table declaration — includes `generation` column.
        // Reused in both the table list and the v5→v6 migration.
        let hnsw_graph_table_v6 = TableDeclaration::new(
            "hnsw_graph",
            vec![
                // Partition key: which embedding model owns this graph node.
                ColumnDeclaration::text("model_id"),
                // Ordinal index of the node within this model's graph
                // (assigned at serialisation time, stable for the life of the graph).
                ColumnDeclaration::int("node_idx"),
                // The item ID stored at this node (matches vectors.item_id).
                ColumnDeclaration::text("node_id"),
                // Layer within the HNSW hierarchical structure (0 = base layer).
                ColumnDeclaration::int("layer"),
                // Serialized neighbour list: little-endian u32 node indices.
                // Rebuilt from the vectors table when the graph is cleared.
                ColumnDeclaration::blob("neighbours"),
                // Shadow-swap generation. Rows with a different generation from
                // the serving generation are silently skipped at load time.
                // DEFAULT 0 gives generation-0 rows to estates that never swapped.
                ColumnDeclaration::int("generation").with_default(TypedValue::Int(0)),
            ],
            vec![
                "model_id".to_string(),
                "node_idx".to_string(),
                "layer".to_string(),
            ],
        );
        SchemaDeclaration::new(
            Self::KIT_ID,
            7,
            vec![
                TableDeclaration::new(
                    "vectors",
                    vec![
                        ColumnDeclaration::uuid("id"),
                        ColumnDeclaration::text("item_id"),
                        // vector_index: 0 for single-vector models; token
                        // position for ColBERT late-interaction.
                        ColumnDeclaration::int("vector_index"),
                        ColumnDeclaration::text("model_id"),
                        ColumnDeclaration::text("model_version"),
                        // kind: VectorKind raw integer (0=Binary,1=Float32,2=Int8).
                        ColumnDeclaration::int("kind"),
                        // dim: number of logical elements (bits for Binary,
                        // floats for Float32, int8s for Int8).
                        ColumnDeclaration::int("dim"),
                        // payload: raw bytes. For Binary: 32-byte Engram wire form.
                        ColumnDeclaration::blob("payload"),
                        // scale: dequantisation multiplier for Int8; NULL for Binary/Float32.
                        ColumnDeclaration::float("scale").nullable(),
                        ColumnDeclaration::timestamp("filed_at"),
                        // ext: nullable JSON slot for per-row metadata that needs no
                        // migration. Span rows store their span bounds and content version
                        // here; centroid_contributions reads it; other rows write NULL.
                        ColumnDeclaration::json("ext").nullable(),
                        // Shadow-swap generation. Serving rows carry the model's
                        // serving_generation (0 for estates with no prior swap).
                        // Shadow rows carry shadow_generation while a build is in flight.
                        // DEFAULT 0 makes un-swapped estates' rows serving-generation rows.
                        // The UNIQUE constraint includes generation so serving rows
                        // (generation = serving_gen) and shadow rows (generation =
                        // shadow_gen) for the same (item_id, vector_index, model_id)
                        // can coexist during a shadow build.
                        ColumnDeclaration::int("generation").with_default(TypedValue::Int(0)),
                    ],
                    vec!["id".to_string()],
                )
                .with_unique_constraints(vec![vec![
                    "item_id".to_string(),
                    "vector_index".to_string(),
                    "model_id".to_string(),
                    "generation".to_string(),
                ]]),
                // HNSW graph storage table (includes generation).
                // Device-local derived state; never synced via ConvergenceKit.
                // Rebuildable from `vectors` at any time.
                hnsw_graph_table_v6.clone(),
                // vector_generations registry — one row per model_id that has
                // ever participated in a shadow swap. Absent row ⇒ serving_generation = 0,
                // no shadow active. `shadow_state` values:
                //   'building'        — shadow in flight; reclaim keeps it until publish or abandon.
                //   'pending-reclaim' — flip committed, superseded rows not yet deleted.
                //   'abandoned'       — last abandoned shadow number, kept so begin never
                //                       reissues it; reclaim leaves this registry row intact.
                // NO Bool columns per schema invariant — state is the TEXT enum plus
                // nullable shadow_generation.
                TableDeclaration::new(
                    "vector_generations",
                    vec![
                        ColumnDeclaration::text("model_id"),
                        ColumnDeclaration::int("serving_generation")
                            .with_default(TypedValue::Int(0)),
                        ColumnDeclaration::int("shadow_generation").nullable(),
                        ColumnDeclaration::text("shadow_state").nullable(),
                    ],
                    vec!["model_id".to_string()],
                ),
            ],
        )
        .with_indices(vec![
            IndexDeclaration::new(
                "idx_vectors_item",
                "vectors",
                vec!["item_id".to_string()],
            ),
            IndexDeclaration::new(
                "idx_vectors_model_item",
                "vectors",
                vec!["model_id".to_string(), "item_id".to_string()],
            ),
            // Serves recent_item_ids (ORDER BY filed_at DESC, item_id ASC). SQLite
            // traverses this ascending (filed_at, item_id) index in reverse, which
            // yields filed_at DESC major order and avoids a full scan + full
            // filesort; reverse traversal also yields item_id DESC, so SQLite still
            // sorts each filed_at tie group by item_id ASC. This is not a covering
            // scan: recent_item_ids filters by the serving-generation predicate,
            // which references `generation` (always) and `model_id` (when the
            // registry has entries), and neither column is in this index, so
            // SQLite consults the main table row for each candidate. Migrated by
            // v3→v4 below.
            IndexDeclaration::new(
                "idx_vectors_filed_at_item",
                "vectors",
                vec!["filed_at".to_string(), "item_id".to_string()],
            ),
            // Serves serving-generation filter (WHERE model_id=? AND generation=?)
            // and batched reclamation scans (WHERE model_id=? AND generation!=?).
            // Migrated onto existing estates by the v5→v6 migration.
            IndexDeclaration::new(
                "idx_vectors_model_generation",
                "vectors",
                vec!["model_id".to_string(), "generation".to_string()],
            ),
            // Serves the span write's delete of an item's previous span rows
            // (WHERE item_id=? AND model_id=? AND kind=? AND generation=?). Without
            // an index carrying all four terms the planner takes
            // idx_vectors_model_generation, whose range is every span row of the
            // model. Migrated onto existing estates by the v6→v7 migration.
            IndexDeclaration::new(
                "idx_vectors_item_model_kind_generation",
                "vectors",
                vec![
                    "item_id".to_string(),
                    "model_id".to_string(),
                    "kind".to_string(),
                    "generation".to_string(),
                ],
            ),
        ])
        .with_migrations(vec![
            // v3 → v4: add idx_vectors_filed_at_item to existing estates.
            // Idempotent: the backend's CREATE INDEX IF NOT EXISTS makes it
            // safe to replay. SQLite backfills the index over existing rows
            // when CREATE INDEX runs against a non-empty table.
            Migration {
                from_version: 3,
                to_version: 4,
                operations: vec![SchemaOperation::AddIndex(IndexDeclaration::new(
                    "idx_vectors_filed_at_item",
                    "vectors",
                    vec!["filed_at".to_string(), "item_id".to_string()],
                ))],
            },
            // v4 → v5: add the hnsw_graph table to existing estates.
            // New estates receive it directly from the schema declaration above (v6 decl).
            // Idempotent: CREATE TABLE IF NOT EXISTS (enforced by the backend).
            Migration {
                from_version: 4,
                to_version: 5,
                operations: vec![SchemaOperation::CreateTable(hnsw_graph_table_v5)],
            },
            // v5 → v6: shadow-swap generation support.
            //
            // Three changes on existing estates:
            //   (a) vectors table: add `generation` column AND change the UNIQUE
            //       constraint from (item_id, vector_index, model_id) to
            //       (item_id, vector_index, model_id, generation). SQLite cannot
            //       ALTER TABLE to change a UNIQUE constraint, so the table is
            //       recreated via four Custom { sqlite } ops. PostgreSQL alters
            //       the table in place via four Custom { postgresql } ops (see
            //       below). Each Custom op carries one dialect only, so each
            //       backend runs its own four and skips the other's. InMemory
            //       ignores Custom ops (they are no-ops in InMemoryStorage);
            //       fresh InMemory databases get the v6 table declaration directly.
            //   (b) hnsw_graph: AddColumn `generation` (idempotent on SQLite,
            //       PostgreSQL and InMemory because the column already exists in
            //       the v6 table declaration for fresh databases).
            //   (c) vector_generations registry: new table (idempotent via CreateTable
            //       which emits CREATE TABLE IF NOT EXISTS on every backend).
            //
            // The ops run inside the migration's transaction (BEGIN IMMEDIATE on
            // SQLite, BEGIN on PostgreSQL). Both dialects are also correct when
            // replayed on a fresh database, whose tables the runner creates at
            // the declared layout before replaying the ladder from version 0.
            // SQLite: vectors_v6 is created, data copied from the just-created
            // (empty) vectors table, vectors dropped, and vectors_v6 renamed —
            // net result is the same v6-schema table. PostgreSQL: the column
            // add and the old-constraint drop are no-ops, and the new constraint
            // is dropped and re-added under the same name. Indices dropped with
            // the old SQLite table are re-added at the end of this migration.
            Migration {
                from_version: 5,
                to_version: 6,
                operations: vec![
                    // (a-1) SQLite: recreate vectors with the new UNIQUE constraint and generation column.
                    SchemaOperation::Custom {
                        sqlite: Some(
                            "CREATE TABLE \"vectors_v6\" (\"id\" TEXT PRIMARY KEY NOT NULL, \
                             \"item_id\" TEXT NOT NULL, \"vector_index\" INTEGER NOT NULL DEFAULT 0, \
                             \"model_id\" TEXT NOT NULL, \"model_version\" TEXT NOT NULL, \
                             \"kind\" INTEGER NOT NULL DEFAULT 0, \"dim\" INTEGER NOT NULL DEFAULT 256, \
                             \"payload\" BLOB NOT NULL, \"scale\" REAL, \"filed_at\" TEXT NOT NULL, \
                             \"ext\" TEXT, \"generation\" INTEGER NOT NULL DEFAULT 0, \
                             UNIQUE(\"item_id\",\"vector_index\",\"model_id\",\"generation\"))"
                                .to_string(),
                        ),
                        postgresql: None,
                    },
                    // (a-2) Copy all existing rows; tag with generation 0 (existing data = serving gen 0).
                    SchemaOperation::Custom {
                        sqlite: Some(
                            "INSERT INTO \"vectors_v6\" \
                             SELECT \"id\",\"item_id\",\"vector_index\",\"model_id\",\"model_version\",\
                             \"kind\",\"dim\",\"payload\",\"scale\",\"filed_at\",\"ext\",0 \
                             FROM \"vectors\""
                                .to_string(),
                        ),
                        postgresql: None,
                    },
                    // (a-3) Drop old vectors table (and its indices — SQLite drops them automatically).
                    SchemaOperation::Custom {
                        sqlite: Some("DROP TABLE \"vectors\"".to_string()),
                        postgresql: None,
                    },
                    // (a-4) Rename vectors_v6 to vectors.
                    SchemaOperation::Custom {
                        sqlite: Some("ALTER TABLE \"vectors_v6\" RENAME TO \"vectors\"".to_string()),
                        postgresql: None,
                    },
                    // (a) PostgreSQL: alter vectors in place. PostgreSQL names an
                    // unnamed table-level UNIQUE constraint
                    // `<table>_<col>_..._<col>_key`, so the v5 constraint that
                    // `with_unique_constraints([[item_id, vector_index, model_id]])`
                    // created is `vectors_item_id_vector_index_model_id_key`, and a
                    // fresh database's v6+ table carries
                    // `vectors_item_id_vector_index_model_id_generation_key`. The
                    // new constraint is added under that same name, so a migrated
                    // estate and a fresh one end with identical catalogs.
                    // ADD COLUMN backfills every existing row with DEFAULT 0 (the
                    // serving generation of an estate that never swapped), so the
                    // old rows satisfy the wider constraint. Dropping the new name
                    // first makes the ADD CONSTRAINT replay-safe on a fresh
                    // database, where the constraint already exists.
                    SchemaOperation::Custom {
                        sqlite: None,
                        postgresql: Some(
                            "ALTER TABLE \"vectors\" ADD COLUMN IF NOT EXISTS \"generation\" BIGINT NOT NULL DEFAULT 0"
                                .to_string(),
                        ),
                    },
                    SchemaOperation::Custom {
                        sqlite: None,
                        postgresql: Some(
                            "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_key\""
                                .to_string(),
                        ),
                    },
                    SchemaOperation::Custom {
                        sqlite: None,
                        postgresql: Some(
                            "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_generation_key\""
                                .to_string(),
                        ),
                    },
                    SchemaOperation::Custom {
                        sqlite: None,
                        postgresql: Some(
                            "ALTER TABLE \"vectors\" ADD CONSTRAINT \"vectors_item_id_vector_index_model_id_generation_key\" \
                             UNIQUE (\"item_id\", \"vector_index\", \"model_id\", \"generation\")"
                                .to_string(),
                        ),
                    },
                    // Re-create all vectors indices dropped with the old SQLite
                    // table (IF NOT EXISTS; on PostgreSQL the first three already
                    // exist and idx_vectors_model_generation is new).
                    SchemaOperation::AddIndex(IndexDeclaration::new(
                        "idx_vectors_item",
                        "vectors",
                        vec!["item_id".to_string()],
                    )),
                    SchemaOperation::AddIndex(IndexDeclaration::new(
                        "idx_vectors_model_item",
                        "vectors",
                        vec!["model_id".to_string(), "item_id".to_string()],
                    )),
                    SchemaOperation::AddIndex(IndexDeclaration::new(
                        "idx_vectors_filed_at_item",
                        "vectors",
                        vec!["filed_at".to_string(), "item_id".to_string()],
                    )),
                    SchemaOperation::AddIndex(IndexDeclaration::new(
                        "idx_vectors_model_generation",
                        "vectors",
                        vec!["model_id".to_string(), "generation".to_string()],
                    )),
                    // (b) Add generation column to hnsw_graph (DEFAULT 0 — existing
                    //     rows all belong to generation 0, the pre-swap serving generation).
                    SchemaOperation::AddColumn {
                        table: "hnsw_graph".to_string(),
                        column: ColumnDeclaration::int("generation")
                            .with_default(TypedValue::Int(0)),
                    },
                    // (c) Create vector_generations registry (idempotent via IF NOT EXISTS).
                    // shadow_state is 'building', 'pending-reclaim', or 'abandoned'.
                    // 'abandoned' retains the last abandoned shadow number so begin never
                    // reissues it; reclaim leaves this registry row intact.
                    SchemaOperation::CreateTable(TableDeclaration::new(
                        "vector_generations",
                        vec![
                            ColumnDeclaration::text("model_id"),
                            ColumnDeclaration::int("serving_generation")
                                .with_default(TypedValue::Int(0)),
                            ColumnDeclaration::int("shadow_generation").nullable(),
                            ColumnDeclaration::text("shadow_state").nullable(),
                        ],
                        vec!["model_id".to_string()],
                    )),
                ],
            },
            // v6 → v7: add idx_vectors_item_model_kind_generation to existing
            // estates. Idempotent (CREATE INDEX IF NOT EXISTS); SQLite backfills
            // the index over the existing rows when it runs.
            Migration {
                from_version: 6,
                to_version: 7,
                operations: vec![SchemaOperation::AddIndex(IndexDeclaration::new(
                    "idx_vectors_item_model_kind_generation",
                    "vectors",
                    vec![
                        "item_id".to_string(),
                        "model_id".to_string(),
                        "kind".to_string(),
                        "generation".to_string(),
                    ],
                ))],
            },
        ])
    }
}
