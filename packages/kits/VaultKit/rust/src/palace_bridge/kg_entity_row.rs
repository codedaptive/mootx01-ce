/// One row of the `entities` table in `knowledge_graph.sqlite3`, as
/// `import_kg_entity` reads it.
pub(super) struct KgEntityRow<'r> {
    pub(super) id: &'r str,
    pub(super) name: &'r str,
    pub(super) created_at: Option<&'r str>,
}
