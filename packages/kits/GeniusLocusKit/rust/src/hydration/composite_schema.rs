use super::component_schemas;
use persistence_kit::schema::SchemaDeclaration;

/// The tableless composite; its version counts the attached Corpus components through their profile.
pub fn composite_schema() -> SchemaDeclaration {
    let attached = corpus_kit::attached_component_declarations();
    let version = component_schemas()
        .iter()
        .filter(|component| attached.iter().all(|part| part.kit_id != component.kit_id))
        .map(|component| match component.kit_id.as_str() {
            "GeniusLocusKit.grants" => component.version - locus_kit::schema::SCHEMA_VERSION,
            _ => component.version,
        })
        .sum();
    SchemaDeclaration::new("GeniusLocusKit", version, vec![])
}
