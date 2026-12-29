/// Every declaration an upgrade brings to its declared version, in order: the bundle kits with
/// the representation claims after the vector store, the standalone components not among them
/// (the attached components are a subset), the passage ranges, then the profiles.
pub fn corpus_upgrade_declarations() -> Vec<persistence_kit::SchemaDeclaration> {
    let mut declarations = super::corpus_declarations();
    declarations.insert(2, synapsekit::VectorRepresentationClaims::schema_declaration());
    for component in crate::standalone_component_declarations() {
        if declarations.iter().all(|declared| declared.kit_id != component.kit_id) {
            declarations.push(component);
        }
    }
    #[cfg(feature = "standalone-passages")]
    declarations.push(crate::CorpusPassagesStore::schema_declaration());
    declarations.extend([crate::attached_declaration(), crate::standalone_declaration()]);
    declarations
}
