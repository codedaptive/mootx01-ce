use super::RECALL_RATINGS_TABLE;
use persistence_kit::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};

/// The rating ledger's schema, declared through PersistenceKit's schema
/// ladder so the DDL is identical on every backend. The name, version and
/// column set match the declaration the 1.8 → 1.9 estate-format capsule
/// applies on populated estates, so `migrate` is a no-op once either has
/// created the table.
pub fn recall_ratings_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "GLKRecallRatings",
        1,
        vec![TableDeclaration::new(
            RECALL_RATINGS_TABLE,
            vec![
                ColumnDeclaration::text("drawer_id"),
                ColumnDeclaration::float("rating"),
                ColumnDeclaration::int("contests"),
                ColumnDeclaration::timestamp("updated_at"),
            ],
            vec!["drawer_id".to_string()],
        )],
    )
}
