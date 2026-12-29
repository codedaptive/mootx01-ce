//! Conformance setup: the `Factory` type and the schema declarations the fixture groups open.

use persistence_kit::{
    ColumnDeclaration, ColumnType, GeneratedColumn, GeneratedExpression, IndexDeclaration,
    SchemaDeclaration, Storage, TableDeclaration,
};

pub type Factory = Box<dyn Fn() -> Box<dyn Storage>>;

pub(super) fn test_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ConformanceTestKit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::bitmap("flags"),
                ColumnDeclaration::text("name"),
                ColumnDeclaration::int("count"),
                ColumnDeclaration::timestamp("created"),
                ColumnDeclaration::bool_col("active").nullable(),
                ColumnDeclaration::float("score").nullable(),
            ],
            vec!["id".to_string()],
        )],
    )
}

pub(super) fn generated_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ConformanceGeneratedKit",
        1,
        vec![TableDeclaration::new(
            "gen_items",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::bitmap("flags"),
                ColumnDeclaration::text("name"),
            ],
            vec!["id".to_string()],
        )
        .with_generated_columns(vec![
            GeneratedColumn::new(
                "low_nibble",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::Column("flags".into())),
                    Box::new(GeneratedExpression::Literal(0x0F)),
                ),
            ),
            GeneratedColumn::new(
                "high_nibble",
                ColumnType::Int,
                GeneratedExpression::BitAnd(
                    Box::new(GeneratedExpression::ShiftRight(
                        Box::new(GeneratedExpression::Column("flags".into())),
                        4,
                    )),
                    Box::new(GeneratedExpression::Literal(0x0F)),
                ),
            ),
            GeneratedColumn::new(
                "has_bit7",
                ColumnType::Bool,
                GeneratedExpression::NotEqual(
                    Box::new(GeneratedExpression::BitAnd(
                        Box::new(GeneratedExpression::Column("flags".into())),
                        Box::new(GeneratedExpression::Literal(0x80)),
                    )),
                    Box::new(GeneratedExpression::Literal(0)),
                ),
            ),
        ])],
    )
    .with_indices(vec![IndexDeclaration::new(
        "idx_gen_low",
        "gen_items",
        vec!["low_nibble".to_string()],
    )])
}

pub(super) fn append_only_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ConformanceAppendOnlyKit",
        1,
        vec![TableDeclaration::new(
            "ledger",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::text("entry"),
                ColumnDeclaration::int("amount"),
            ],
            vec!["id".to_string()],
        )
        .append_only()],
    )
}

/// Schema mirroring how SynapseKit stores embeddings on a backend: a keyed row
/// with an opaque binary vector payload (`payload_binary`, e.g. a 32-byte
/// packed Engram/fingerprint) and a float32 payload (`payload_float32`, e.g. a
/// 384-d MiniLM embedding serialized to bytes). Plain BLOB columns —
/// PersistenceKit owns no vector engine.
pub(super) fn vector_accommodation_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ConformanceVectorAccommodationKit",
        1,
        vec![TableDeclaration::new(
            "vector_rows",
            vec![
                ColumnDeclaration::uuid("id"),
                ColumnDeclaration::blob("payload_binary"),
                ColumnDeclaration::blob("payload_float32"),
                ColumnDeclaration::text("model_id"),
                ColumnDeclaration::int("dim"),
            ],
            vec!["id".to_string()],
        )],
    )
}
