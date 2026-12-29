use super::BundleStore;
use persistence_kit::{ColumnDeclaration, IndexDeclaration, Migration, SchemaDeclaration, TableDeclaration};

impl BundleStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        let stamp = [
            ColumnDeclaration::int("physical_time"),
            ColumnDeclaration::int("logical_count"),
            ColumnDeclaration::int("node_id"),
        ];
        let index = IndexDeclaration::new(
            "idx_chunks_hlc", "chunks",
            stamp.iter().map(|column| column.name.clone()).chain(["id".into()]).collect(),
        );
        let [physical_time, logical_count, node_id] = stamp;
        SchemaDeclaration::new(
            "CorpusKit",
            5,
            vec![TableDeclaration::new(
                "chunks",
                vec![
                    ColumnDeclaration::uuid("id"),
                    ColumnDeclaration::text("source_id"),
                    ColumnDeclaration::int("start_offset"),
                    ColumnDeclaration::int("length"),
                    ColumnDeclaration::text("text"),
                    ColumnDeclaration::hlc("hlc"),
                    physical_time,
                    logical_count,
                    node_id,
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
            )],
        )
        .with_indices(vec![
            IndexDeclaration::new("idx_chunks_source", "chunks", vec!["source_id".to_string()]),
            index,
        ])
        .with_migrations(vec![
            Migration { from_version: 0, to_version: 5, operations: vec![] },
        ])
    }
}
