use super::CorpusIndexStateStore;
use super::shared_rows_retained_index::shared_rows_retained_index;
use persistence_kit::{
    ColumnDeclaration, Migration, SchemaDeclaration, SchemaOperation,
    TableDeclaration, TypedValue,
};

impl CorpusIndexStateStore {
    pub fn schema_declaration() -> SchemaDeclaration {
        let index = shared_rows_retained_index();
        SchemaDeclaration::new(
            "CorpusKitIndexState",
            5,
            vec![
                TableDeclaration::new(
                    "corpus_index_state",
                    vec![
                        ColumnDeclaration::text("content_id"),
                        ColumnDeclaration::int("revision"),
                        ColumnDeclaration::text("digest"),
                        ColumnDeclaration::int("index_version"),
                        ColumnDeclaration::text("applied_cursor").nullable(),
                        ColumnDeclaration::timestamp("updated_at"),
                        ColumnDeclaration::bitmap("operational_bitmap"),
                    ],
                    vec!["content_id".to_string()],
                ),
                TableDeclaration::new(
                    "corpus_bitmap_generation",
                    vec![
                        ColumnDeclaration::int("singleton_id"),
                        ColumnDeclaration::int("basis_generation")
                            .with_default(TypedValue::Int(0)),
                    ],
                    vec!["singleton_id".to_string()],
                ),
            ],
        )
        .with_indices(vec![index.clone()])
        .with_migrations(vec![
        Migration {
            from_version: 1,
            to_version: 2,
            operations: vec![
                SchemaOperation::AddColumn {
                    table: "corpus_index_state".to_string(),
                    column: ColumnDeclaration::bitmap("operational_bitmap"),
                },
                SchemaOperation::CreateTable(TableDeclaration::new(
                    "corpus_bitmap_generation",
                    vec![
                        ColumnDeclaration::int("singleton_id"),
                        ColumnDeclaration::int("basis_generation")
                            .with_default(TypedValue::Int(0)),
                    ],
                    vec!["singleton_id".to_string()],
                )),
            ],
        },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::AddColumn {
                table: "corpus_index_state".to_string(),
                column: ColumnDeclaration::text("composition_policy")
                    .with_default(TypedValue::Text(String::new())),
            }],
        },
        Migration {
            from_version: 3,
            to_version: 4,
            operations: vec![SchemaOperation::DropColumn {
                table: "corpus_index_state".to_string(),
                column_name: "composition_policy".to_string(),
            }],
        },
        Migration {
            from_version: 4,
            to_version: 5,
            operations: vec![SchemaOperation::AddIndex(index)],
        },
        ])
    }
}
