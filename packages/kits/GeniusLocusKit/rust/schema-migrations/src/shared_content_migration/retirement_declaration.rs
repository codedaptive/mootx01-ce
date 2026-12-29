// The declared migration that retires the legacy copy-lane tables.

use persistence_kit::{Migration, SchemaDeclaration, SchemaOperation};

/// The DECLARED PersistenceKit migration retiring the copy-lane tables.
pub(super) fn retirement_declaration() -> SchemaDeclaration {
    let operations = vec![
        SchemaOperation::DropIndex {
            name: "idx_chunks_source".to_string(),
        },
        SchemaOperation::DropIndex {
            name: "idx_chunks_hlc".to_string(),
        },
        SchemaOperation::DropTable {
            name: "chunks".to_string(),
        },
        SchemaOperation::DropTable {
            name: "corpus_metadata".to_string(),
        },
    ];
    SchemaDeclaration::new("CorpusKit", 4, vec![]).with_migrations(vec![
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![],
        },
        Migration {
            from_version: 3,
            to_version: 4,
            operations,
        },
    ])
}
