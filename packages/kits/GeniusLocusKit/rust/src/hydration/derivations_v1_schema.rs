// hydration/derivations_v1_schema.rs — the frozen GeniusLocusKitDerivations v1 declaration.

use persistence_kit::schema::SchemaDeclaration;
/// Frozen GeniusLocusKitDerivations v1: the derivation tables before
/// `derivation_results.quality_rank`, with no migration ladder. Only
/// `open_existing` takes it, on an estate whose derivations ledger records v1
/// (a format 1.15 or older estate), because the live v2 declaration fails that
/// ledger gate. Format capsules use it; nothing creates it. Swift twin:
/// `GeniusLocusKitSchema.derivationsV1Declaration`.
pub fn derivations_v1_schema() -> SchemaDeclaration {
    let mut schema = crate::derivations::DerivationStore::schema_declaration();
    schema.version = 1;
    schema.migrations.clear();
    for table in &mut schema.tables {
        if table.name == "derivation_results" { table.columns.retain(|column| column.name != "quality_rank"); }
    }
    schema
}
