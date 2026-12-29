// hydration/pre_p03_composite_schema.rs — the frozen composite from before the derivation tables.

use persistence_kit::schema::SchemaDeclaration;
use super::pre_p06_composite_schema;
use super::derivation_hops_after_v1::derivation_hops_after_v1;
/// Frozen composite from before the derivation tables existed, used only for
/// historical validation. Remove both derivation declarations from the already
/// wing-lexicon-free schema, preserving every older table, index and version addend.
pub fn pre_p03_composite_schema() -> SchemaDeclaration {
    let mut schema = pre_p06_composite_schema();
    let derivations = crate::derivations::DerivationStore::schema_declaration();
    let bindings = locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration();
    // The chain above already took the derivation hops after v1 off; the v1
    // addend goes here.
    schema.version -= derivations.version - derivation_hops_after_v1() + bindings.version;
    schema.tables.retain(|table| !derivations.tables.iter().chain(bindings.tables.iter()).any(|old| old.name == table.name));
    schema.indices.retain(|index| !derivations.indices.iter().chain(bindings.indices.iter()).any(|old| old.name == index.name));
    schema
}
