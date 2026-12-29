// provider_configuration.rs: `provider_configuration`, the provider-configuration component at the split.

use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

/// The provider-configuration component at the split.
pub(super) fn provider_configuration() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "CorpusKitProviderConfiguration",
        1,
        vec![TableDeclaration::new(
            "corpus_provider_configuration",
            vec![
                ColumnDeclaration::int("singleton_id"),
                ColumnDeclaration::text("generation_token"),
                ColumnDeclaration::timestamp("updated_at"),
            ],
            vec!["singleton_id".to_string()],
        )],
    )
}
