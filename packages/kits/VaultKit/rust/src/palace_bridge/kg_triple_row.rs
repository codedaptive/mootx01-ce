/// One row of the `triples` table in `knowledge_graph.sqlite3`, as
/// `import_kg_triple` reads it.
pub(super) struct KgTripleRow<'r> {
    pub(super) id: &'r str,
    pub(super) subject: &'r str,
    pub(super) predicate: &'r str,
    pub(super) object: &'r str,
    pub(super) valid_from: Option<&'r str>,
    pub(super) valid_to: Option<&'r str>,
    pub(super) confidence_text: Option<&'r str>,
    pub(super) source_drawer_id: &'r str,
}
