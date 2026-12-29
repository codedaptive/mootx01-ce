use super::{basis_meta_table, BasisStore};
use persistence_kit::{ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation, TableDeclaration, TypedValue};

impl BasisStore {
    /// Schema declaration for the basis part table and the basis metadata table.
    ///
    /// `corpus_provider_basis` holds one row per part of a basis blob, keyed by
    /// (model_id, model_version, part_index). `corpus_provider_basis_meta` holds
    /// one row per (model_id, model_version). Neither is append-only: a retrain
    /// replaces the rows of its key.
    pub fn schema_declaration() -> SchemaDeclaration {
        SchemaDeclaration::new(
            "CorpusKitBasis",
            5,
            vec![
                TableDeclaration::new(
                    "corpus_provider_basis",
                    vec![
                        ColumnDeclaration::text("model_id"),
                        ColumnDeclaration::text("model_version"),
                        ColumnDeclaration::int("part_index").with_default(TypedValue::Int(0)),
                        ColumnDeclaration::blob("basis"),
                        ColumnDeclaration::timestamp("trained_at"),
                        ColumnDeclaration::int("trained_chunk_count"),
                        ColumnDeclaration::json("ext").nullable(),
                    ],
                    vec![
                        "model_id".to_string(),
                        "model_version".to_string(),
                        "part_index".to_string(),
                    ],
                ),
                basis_meta_table(),
            ],
        )
        .with_migrations(vec![
            Migration {
                from_version: 2,
                to_version: 3,
                operations: vec![SchemaOperation::AddColumn {
                    table: "corpus_provider_basis".to_string(),
                    column: ColumnDeclaration::int("part_index").with_default(TypedValue::Int(0)),
                }],
            },
            Migration {
                from_version: 3,
                to_version: 4,
                operations: vec![SchemaOperation::Custom {
                    sqlite: Some(
                        r#"CREATE TABLE "corpus_provider_basis__v4" (
  "model_id" TEXT NOT NULL,
  "model_version" TEXT NOT NULL,
  "part_index" INTEGER NOT NULL DEFAULT 0,
  "basis" BLOB NOT NULL,
  "trained_at" TEXT NOT NULL,
  "trained_chunk_count" INTEGER NOT NULL,
  "ext" BLOB,
  PRIMARY KEY ("model_id", "model_version", "part_index")
);
INSERT INTO "corpus_provider_basis__v4"
  ("model_id", "model_version", "part_index", "basis", "trained_at", "trained_chunk_count", "ext")
  SELECT "model_id", "model_version", "part_index", "basis", "trained_at", "trained_chunk_count", "ext"
  FROM "corpus_provider_basis";
DROP TABLE "corpus_provider_basis";
ALTER TABLE "corpus_provider_basis__v4" RENAME TO "corpus_provider_basis";"#
                            .to_string(),
                    ),
                    postgresql: None,
                }],
            },
            Migration {
                from_version: 4,
                to_version: 5,
                operations: vec![SchemaOperation::CreateTable(basis_meta_table())],
            },
        ])
    }
}
