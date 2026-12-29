use crate::migration_orchestration::OriginEntry;

pub(in crate::migration_live) fn origin(entries: &[(&str, &str)]) -> Vec<OriginEntry> {
    entries
        .iter()
        .map(|(id, c)| OriginEntry {
            id: id.to_string(),
            content: c.to_string(),
        })
        .collect()
}
