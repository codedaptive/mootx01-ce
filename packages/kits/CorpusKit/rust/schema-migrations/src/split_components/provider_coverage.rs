// provider_coverage.rs: `provider_coverage`, the provider-coverage component at the split.

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

/// The provider-coverage component at the split.
pub(super) fn provider_coverage() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitProviderCoverage",
        1,
        vec![TableDeclaration::new(
            "corpus_provider_coverage",
            vec![
                ColumnDeclaration::text("content_id"),
                ColumnDeclaration::text("model_id"),
                ColumnDeclaration::text("basis_digest"),
                ColumnDeclaration::timestamp("updated_at"),
            ],
            vec!["content_id".to_string(), "model_id".to_string()],
        )],
    )
}
