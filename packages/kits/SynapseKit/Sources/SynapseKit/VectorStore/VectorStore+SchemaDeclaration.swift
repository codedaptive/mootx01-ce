// VectorStore+SchemaDeclaration.swift
// The version-7 schema declaration and its migration ladder.
// Over 150 lines: one declaration (schemaDeclaration, 330 lines with its doc comment);
// splitting it would change logic.

import PersistenceKit

extension VectorStore {

    /// Schema declaration consumed by Storage.open(schema:).
    ///
    /// Version 7. Three tables:
    ///   - `vectors`: one row per (item_id, vector_index, model_id, generation),
    ///     the UNIQUE constraint. `generation` lets serving and shadow rows for
    ///     the same position coexist during a shadow build.
    ///   - `hnsw_graph`: the float-lane HNSW graph, one row per node per layer,
    ///     stamped with the generation it indexes. Device-local, never in
    ///     ConvergenceKit sync manifests.
    ///   - `vector_generations`: the shadow-swap registry (model_id PK,
    ///     serving_generation, nullable shadow_generation, nullable TEXT
    ///     shadow_state).
    /// The `migrations` list carries each existing estate from version 3 to 7.
    public static let schemaDeclaration = SchemaDeclaration(
        kitID: kitID,
        version: 7,
        tables: [
            // The UNIQUE constraint includes `generation` so serving rows
            // (generation = serving_gen) and shadow rows (generation =
            // shadow_gen) for the same (item_id, vector_index, model_id)
            // can coexist during a shadow build. The v5 → v6 migration
            // below recreates the table on SQLite and alters it in place on
            // PostgreSQL to install the constraint.
            TableDeclaration(
                name: "vectors",
                columns: [
                    .uuid("id"),
                    .text("item_id", nullable: false),
                    .int("vector_index", nullable: false),
                    .text("model_id", nullable: false),
                    .text("model_version", nullable: false),
                    .int("kind", nullable: false),
                    .int("dim", nullable: false),
                    .blob("payload", nullable: false),
                    .float("scale", nullable: true),
                    .timestamp("filed_at", nullable: false),
                    // Nullable `.json` slot for per-row metadata that needs no
                    // migration. Span rows store their span bounds and content
                    // version here (`encodeSpanExt` / `decodeSpanExt`), and
                    // `centroidContributions` reads it; other rows write NULL.
                    .json("ext", nullable: true),
                    // Shadow-swap generation. Serving rows carry the model's
                    // serving_generation (0 for estates with no prior swap).
                    // Shadow rows carry shadow_generation while a build is in
                    // flight. DEFAULT 0 makes rows migrated from an estate with
                    // no generation column read as serving-generation rows.
                    ColumnDeclaration(name: "generation", type: .int, nullable: false, defaultValue: .int(0))
                ],
                primaryKey: ["id"],
                uniqueConstraints: [["item_id", "vector_index", "model_id", "generation"]]
            ),
            // hnsw_graph — float-lane HNSW graph store. Device-local;
            // never in ConvergenceKit sync manifests (rebuildable derived
            // accelerator, not source-of-truth data). Primary key is
            // (model_id, node_idx, layer): one row per node-per-layer
            // neighbour list. `neighbours` is a packed little-endian Int32
            // array of node_idx values. Written by a rebuild (a retrain's
            // post-publish rebuild, a shadow swap), BETA compaction, and
            // incremental encode-path inserts.
            // The `generation` column lets VectorStore load only the
            // serving-generation graph and reclaim retired generations.
            TableDeclaration(
                name: "hnsw_graph",
                columns: [
                    .text("model_id", nullable: false),
                    .int("node_idx", nullable: false),
                    .text("node_id", nullable: false),
                    .int("layer", nullable: false),
                    .blob("neighbours", nullable: false),
                    ColumnDeclaration(name: "generation", type: .int, nullable: false, defaultValue: .int(0))
                ],
                primaryKey: ["model_id", "node_idx", "layer"]
            ),
            // vector_generations registry — one row per model_id that has
            // ever participated in a shadow swap. Absent row ⇒ serving_generation
            // = 0, no shadow active. `shadow_state` values:
            //   'building'        — shadow in flight; reclaim keeps it until publish or abandon.
            //   'pending-reclaim' — flip committed, superseded rows not yet deleted.
            //   'abandoned'       — last abandoned shadow number, kept so begin
            //                      never reissues it; reclaim leaves it.
            // NO Bool columns per schema invariant — state is the TEXT enum plus
            // nullable shadow_generation. Populated at beginShadowGeneration;
            // updated at publishShadowGeneration or abandonShadowGeneration;
            // reclaimSupersededGenerations clears only 'pending-reclaim'.
            TableDeclaration(
                name: "vector_generations",
                columns: [
                    .text("model_id", nullable: false),
                    ColumnDeclaration(name: "serving_generation", type: .int, nullable: false, defaultValue: .int(0)),
                    .int("shadow_generation", nullable: true),
                    .text("shadow_state", nullable: true)
                ],
                primaryKey: ["model_id"]
            )
        ],
        indices: [
            IndexDeclaration(
                name: "idx_vectors_item",
                table: "vectors",
                columns: ["item_id"],
                unique: false
            ),
            IndexDeclaration(
                name: "idx_vectors_model_item",
                table: "vectors",
                columns: ["model_id", "item_id"],
                unique: false
            ),
            // Serves recentItemIDs ORDER BY filed_at DESC, item_id ASC. SQLite
            // traverses this ascending (filed_at, item_id) index in reverse,
            // which yields filed_at DESC major order and avoids a full scan +
            // full filesort; reverse traversal also yields item_id DESC, so
            // SQLite still sorts each filed_at tie group by item_id ASC.
            // This is not a covering scan: recentItemIDs filters by the
            // serving-generation predicate, which references `generation`
            // (always) and `model_id` (when the registry has entries), and
            // neither column is in this index, so SQLite consults the main
            // table row for each candidate. Migrated onto existing estates by
            // Migration v3→v4.
            IndexDeclaration(
                name: "idx_vectors_filed_at_item",
                table: "vectors",
                columns: ["filed_at", "item_id"],
                unique: false
            ),
            // Serves the serving-generation filter (WHERE model_id=? AND
            // generation=?) and batched reclamation scans. Migrated onto
            // existing estates by Migration v5→v6.
            IndexDeclaration(
                name: "idx_vectors_model_generation",
                table: "vectors",
                columns: ["model_id", "generation"],
                unique: false
            ),
            // Serves the span write's delete of an item's previous span
            // rows (WHERE item_id=? AND model_id=? AND kind=? AND generation=?).
            // Without an index carrying all four terms the planner takes
            // idx_vectors_model_generation for that predicate, whose range is
            // every span row of the model, so each drawer's write would walk the
            // whole span set. Migrated onto existing estates by Migration v6→v7.
            IndexDeclaration(
                name: "idx_vectors_item_model_kind_generation",
                table: "vectors",
                columns: ["item_id", "model_id", "kind", "generation"],
                unique: false
            )
        ],
        migrations: [
            // v3 → v4: add idx_vectors_filed_at_item to existing estates.
            // Idempotent: SQLite's CREATE INDEX IF NOT EXISTS makes it safe to
            // replay. The index backfill is handled automatically by SQLite when
            // CREATE INDEX runs against a non-empty table.
            Migration(
                fromVersion: 3,
                toVersion: 4,
                operations: [
                    .addIndex(IndexDeclaration(
                        name: "idx_vectors_filed_at_item",
                        table: "vectors",
                        columns: ["filed_at", "item_id"],
                        unique: false
                    ))
                ]
            ),
            // v4 → v5: add hnsw_graph table to existing estates.
            // Idempotent: the .createTable operation emits CREATE TABLE IF NOT
            // EXISTS, so it is safe to replay on fresh databases (which also
            // apply this migration from the initial open). Rows are written by
            // a rebuild (retrain post-publish, shadow swap), BETA compaction, and
            // incremental encode-path inserts (flushed in flush()). The table
            // starts empty on new estates until the first rebuild runs or
            // flush() is called after the corpus
            // exceeds hnswThreshold.
            Migration(
                fromVersion: 4,
                toVersion: 5,
                operations: [
                    .createTable(TableDeclaration(
                        name: "hnsw_graph",
                        columns: [
                            .text("model_id", nullable: false),
                            .int("node_idx", nullable: false),
                            .text("node_id", nullable: false),
                            .int("layer", nullable: false),
                            .blob("neighbours", nullable: false)
                        ],
                        primaryKey: ["model_id", "node_idx", "layer"]
                    ))
                ]
            ),
            // v5 → v6: shadow-swap generation support.
            //
            // Three changes on existing estates:
            //   (a) vectors table: add `generation` column AND change the UNIQUE
            //       constraint from (item_id, vector_index, model_id) to
            //       (item_id, vector_index, model_id, generation). SQLite cannot
            //       ALTER TABLE to change a UNIQUE constraint, so the table is
            //       recreated via four .custom(sqlite:) ops. PostgreSQL alters
            //       the table in place via four .custom(postgresql:) ops (see
            //       below). Each .custom op carries one dialect only, so each
            //       backend runs its own four and skips the other's. InMemory
            //       ignores .custom ops (they are no-ops in InMemoryStorage);
            //       fresh InMemory databases get the v6 table declaration directly.
            //   (b) hnsw_graph: addColumn `generation` (idempotent on SQLite,
            //       PostgreSQL and InMemory because the column already exists in
            //       the v6 table declaration for fresh databases).
            //   (c) vector_generations registry: new table (idempotent via createTable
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
            Migration(
                fromVersion: 5,
                toVersion: 6,
                operations: [
                    // (a) SQLite: recreate vectors with the new UNIQUE constraint.
                    .custom(
                        sqlite: "CREATE TABLE \"vectors_v6\" (\"id\" TEXT PRIMARY KEY NOT NULL, \"item_id\" TEXT NOT NULL, \"vector_index\" INTEGER NOT NULL DEFAULT 0, \"model_id\" TEXT NOT NULL, \"model_version\" TEXT NOT NULL, \"kind\" INTEGER NOT NULL DEFAULT 0, \"dim\" INTEGER NOT NULL DEFAULT 256, \"payload\" BLOB NOT NULL, \"scale\" REAL, \"filed_at\" TEXT NOT NULL, \"ext\" TEXT, \"generation\" INTEGER NOT NULL DEFAULT 0, UNIQUE(\"item_id\",\"vector_index\",\"model_id\",\"generation\"))",
                        postgresql: nil
                    ),
                    .custom(
                        sqlite: "INSERT INTO \"vectors_v6\" SELECT \"id\",\"item_id\",\"vector_index\",\"model_id\",\"model_version\",\"kind\",\"dim\",\"payload\",\"scale\",\"filed_at\",\"ext\",0 FROM \"vectors\"",
                        postgresql: nil
                    ),
                    .custom(
                        sqlite: "DROP TABLE \"vectors\"",
                        postgresql: nil
                    ),
                    .custom(
                        sqlite: "ALTER TABLE \"vectors_v6\" RENAME TO \"vectors\"",
                        postgresql: nil
                    ),
                    // (a) PostgreSQL: alter vectors in place. PostgreSQL names an
                    // unnamed table-level UNIQUE constraint
                    // `<table>_<col>_..._<col>_key`, so the v5 constraint that
                    // `uniqueConstraints: [["item_id", "vector_index", "model_id"]]`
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
                    .custom(
                        sqlite: nil,
                        postgresql: "ALTER TABLE \"vectors\" ADD COLUMN IF NOT EXISTS \"generation\" BIGINT NOT NULL DEFAULT 0"
                    ),
                    .custom(
                        sqlite: nil,
                        postgresql: "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_key\""
                    ),
                    .custom(
                        sqlite: nil,
                        postgresql: "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_generation_key\""
                    ),
                    .custom(
                        sqlite: nil,
                        postgresql: "ALTER TABLE \"vectors\" ADD CONSTRAINT \"vectors_item_id_vector_index_model_id_generation_key\" UNIQUE (\"item_id\", \"vector_index\", \"model_id\", \"generation\")"
                    ),
                    // Re-create all vectors indices dropped with the old SQLite
                    // table (IF NOT EXISTS; on PostgreSQL the first three already
                    // exist and idx_vectors_model_generation is new).
                    .addIndex(IndexDeclaration(
                        name: "idx_vectors_item",
                        table: "vectors",
                        columns: ["item_id"],
                        unique: false
                    )),
                    .addIndex(IndexDeclaration(
                        name: "idx_vectors_model_item",
                        table: "vectors",
                        columns: ["model_id", "item_id"],
                        unique: false
                    )),
                    .addIndex(IndexDeclaration(
                        name: "idx_vectors_filed_at_item",
                        table: "vectors",
                        columns: ["filed_at", "item_id"],
                        unique: false
                    )),
                    .addIndex(IndexDeclaration(
                        name: "idx_vectors_model_generation",
                        table: "vectors",
                        columns: ["model_id", "generation"],
                        unique: false
                    )),
                    // (b) Add generation column to hnsw_graph.
                    .addColumn(
                        table: "hnsw_graph",
                        column: ColumnDeclaration(name: "generation", type: .int, nullable: false, defaultValue: .int(0))
                    ),
                    // (c) Create vector_generations registry.
                    .createTable(TableDeclaration(
                        name: "vector_generations",
                        columns: [
                            .text("model_id", nullable: false),
                            ColumnDeclaration(name: "serving_generation", type: .int, nullable: false, defaultValue: .int(0)),
                            .int("shadow_generation", nullable: true),
                            .text("shadow_state", nullable: true)
                        ],
                        primaryKey: ["model_id"]
                    ))
                ]
            ),
            // v6 → v7: add idx_vectors_item_model_kind_generation to existing
            // estates. Idempotent (CREATE INDEX IF NOT EXISTS); SQLite backfills
            // the index over the existing rows when it runs.
            Migration(
                fromVersion: 6,
                toVersion: 7,
                operations: [
                    .addIndex(IndexDeclaration(
                        name: "idx_vectors_item_model_kind_generation",
                        table: "vectors",
                        columns: ["item_id", "model_id", "kind", "generation"],
                        unique: false
                    ))
                ]
            )
        ]
    )
}
