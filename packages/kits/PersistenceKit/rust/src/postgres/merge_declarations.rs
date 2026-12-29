//! `merge_declarations`: folding a kit's schema into the storage's declaration view.

use super::*;

/// Fold `schema` into the declarations the storage reads with. Several kits
/// share one storage (CorpusKit migrates five schemas onto one), so a later
/// kit's open must not hide an earlier kit's tables: the reader would then
/// select `*` with no column types and every non-BIGINT column would fail to
/// decode (I-3a). A table or index `schema` declares replaces a same-named
/// one, so a kit's newer version brings its newer layout; tables its ladder
/// drops leave the view. The first declaration's kit id and version stay, as
/// on SQLite, where the per-kit ledger, not this view, carries versions.
pub(super) fn merge_declarations(current: &mut Option<SchemaDeclaration>, schema: &SchemaDeclaration) {
    let Some(existing) = current else {
        *current = Some(schema.clone());
        return;
    };
    for table in &schema.tables {
        match existing.tables.iter_mut().find(|t| t.name == table.name) {
            Some(slot) => *slot = table.clone(),
            None => existing.tables.push(table.clone()),
        }
    }
    for index in &schema.indices {
        match existing.indices.iter_mut().find(|i| i.name == index.name) {
            Some(slot) => *slot = index.clone(),
            None => existing.indices.push(index.clone()),
        }
    }
    let dropped: Vec<&String> = schema
        .migrations
        .iter()
        .flat_map(|m| m.operations.iter())
        .filter_map(|op| match op {
            crate::schema::SchemaOperation::DropTable { name } => Some(name),
            _ => None,
        })
        .filter(|name| !schema.tables.iter().any(|t| &t.name == *name))
        .collect();
    existing.tables.retain(|t| !dropped.contains(&&t.name));
}
