// hydration/pre_p06_composite_schema.rs — the frozen 1.11 composite.

use persistence_kit::schema::SchemaDeclaration;
use super::pre_p11_composite_schema;
/// Frozen 1.11 composite: the derivation tables exist, the wing lexicon does not.
pub fn pre_p06_composite_schema() -> SchemaDeclaration {
    let mut schema = pre_p11_composite_schema();
    let wing = corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration();
    schema.version -= wing.version;
    schema.tables.retain(|table| !wing.tables.iter().any(|old| old.name == table.name));
    schema.indices.retain(|index| !wing.indices.iter().any(|old| old.name == index.name));
    schema
}
