// source_ids_for_chunks.rs: `Corpus::source_ids_for_chunks`, maps chunk ids to source ids.

use super::*;

impl Corpus {
    /// Resolve chunk IDs to the source (drawer) IDs that own them.
    ///
    /// Reads the warm in-memory `chunk_source_map` (chunk id → source_id)
    /// that `open()` loads and every ingest maintains — no table scan, no
    /// body decode. IDs with no mapping are simply absent from the result.
    ///
    /// Used by `EstateCoordinator::hunt_contradictions` to map vector rows —
    /// which the encode pipeline keys by CHUNK UUID — back to the drawers
    /// whose content they embed.
    pub fn source_ids_for_chunks(
        &self,
        ids: &[uuid::Uuid],
    ) -> std::collections::HashMap<uuid::Uuid, String> {
        let map = self.chunk_source_map.lock().unwrap();
        let mut out = std::collections::HashMap::with_capacity(ids.len());
        for id in ids {
            if let Some(source) = map.get(id) {
                out.insert(*id, source.clone());
            }
        }
        out
    }
}
