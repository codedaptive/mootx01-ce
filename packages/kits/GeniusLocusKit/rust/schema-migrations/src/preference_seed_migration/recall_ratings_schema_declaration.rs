// The 1.8 -> 1.9 capsule's handle on the recall rating ledger's schema.

use persistence_kit::SchemaDeclaration;

/// The capsule's handle on the recall rating ledger's schema. The table is
/// declared once, in LocusKit (`recall_rating::recall_ratings_schema`); this
/// is the same value, so the capsule and `DrawerStoreCore`'s first-use
/// creation apply an identical kit id, version and column set and `migrate`
/// is a no-op once either has created the table.
pub fn recall_ratings_schema_declaration() -> SchemaDeclaration {
    locus_kit::recall_rating::recall_ratings_schema()
}
