/// Partition origin `(id, content)` pairs into the ids worth migrating
/// (non-empty after trimming) and the ids dropped as unmigratable,
/// order-preserving within each bucket. Returns `(migratable, dropped)`.
pub fn partition_origin(entries: &[(String, String)]) -> (Vec<String>, Vec<String>) {
    let mut migratable = Vec::new();
    let mut dropped = Vec::new();
    for (id, content) in entries {
        if content.trim().is_empty() {
            dropped.push(id.clone());
        } else {
            migratable.push(id.clone());
        }
    }
    (migratable, dropped)
}
