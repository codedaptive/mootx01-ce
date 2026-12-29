//! Drawer node-name resolution.
use super::*;

impl DrawerStoreCore {
    /// Resolve parent_node_id values to (wing_name, room_name) pairs.
    ///
    /// Fetches room nodes by their IDs, then fetches their parent wing
    /// nodes to build the display-name lookup. Used by the supersession
    /// cascade to populate tunnel wing/room fields from node tree.
    pub(super) fn resolve_node_names(
        &self,
        parent_node_ids: &[String],
    ) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        Self::resolve_node_names_in(&*self.storage.row_store(), parent_node_ids)
    }

    /// `resolve_node_names` through a chosen row store: the shared store, or an
    /// open transaction's own rows (`insert_capture_batch`).
    ///
    /// Each id is looked up in every stored spelling (LOCUSKIT_SPEC § ID binding),
    /// and the result is keyed by the spelling the caller supplied: a drawer
    /// written by the Swift port under a Rust room reads its names back under its
    /// own `parent_node_id`. Every internal map is keyed by `id_key`, so a
    /// reference stored in one spelling meets the node row stored in the other.
    pub(super) fn resolve_node_names_in(
        row_store: &dyn RowStore,
        parent_node_ids: &[String],
    ) -> Result<BTreeMap<String, (String, String)>, LocusKitError> {
        if parent_node_ids.is_empty() {
            return Ok(BTreeMap::new());
        }
        let unique: BTreeSet<String> = parent_node_ids.iter().cloned().collect();
        let spellings = |ids: &BTreeSet<String>| -> BTreeSet<String> {
            texts_id_spellings(&ids.iter().collect::<Vec<_>>()).into_iter().collect()
        };
        // Chunked at 900 spellings per query: a large-wing estate resolves
        // thousands of room ids here at estate open (rebuild_container_
        // fingerprints), and an unchunked Or-chain exceeds SQLite's
        // ~1000 expression-depth cap. The spellings are expanded before the
        // chunking, so the cap holds. See ID_BATCH_CHUNK_SIZE.
        let room_rows = query_by_id_chunks(row_store, T_NODES, "id", &spellings(&unique), &[])?;
        // Room key -> (display name, wing key).
        let mut room_map: BTreeMap<String, (String, String)> = BTreeMap::new();
        let mut wing_ids: BTreeSet<String> = BTreeSet::new();
        // A parent at depth 3 is a chest (ADR-026): its room is one hop up. The
        // chest resolves to its room's names, so every reader keyed by a
        // drawer's parent still gets (wing, room).
        let mut chest_room_keys: BTreeMap<String, String> = BTreeMap::new();
        let mut chest_room_ids: BTreeSet<String> = BTreeSet::new();
        for row in &room_rows {
            let key = id_key(&string_value_of(row.get("id")));
            let display_name = string_value_of(row.get("display_name"));
            let parent_id = string_value_of(row.get("parent_id"));
            if matches!(row.get("depth"), Some(TypedValue::Int(3))) {
                chest_room_keys.insert(key, id_key(&parent_id));
                chest_room_ids.insert(parent_id);
                continue;
            }
            room_map.insert(key, (display_name, id_key(&parent_id)));
            wing_ids.insert(parent_id);
        }
        if !chest_room_ids.is_empty() {
            for row in &query_by_id_chunks(row_store, T_NODES, "id", &spellings(&chest_room_ids), &[])? {
                let parent_id = string_value_of(row.get("parent_id"));
                room_map.insert(
                    id_key(&string_value_of(row.get("id"))),
                    (string_value_of(row.get("display_name")), id_key(&parent_id)),
                );
                wing_ids.insert(parent_id);
            }
        }
        let mut wing_names: BTreeMap<String, String> = BTreeMap::new();
        if !wing_ids.is_empty() {
            // Same 900-spelling chunking as the room lookup above: a 5000-wing
            // estate yields >1000 distinct parent wing ids in one call.
            let wing_rows = query_by_id_chunks(row_store, T_NODES, "id", &spellings(&wing_ids), &[])?;
            for row in &wing_rows {
                wing_names.insert(
                    id_key(&string_value_of(row.get("id"))),
                    string_value_of(row.get("display_name")),
                );
            }
        }
        let mut result: BTreeMap<String, (String, String)> = BTreeMap::new();
        for supplied in &unique {
            let key = id_key(supplied);
            let room_key = chest_room_keys.get(&key).unwrap_or(&key);
            if let Some((room_display, wing_key)) = room_map.get(room_key) {
                let wing_name = wing_names.get(wing_key).cloned().unwrap_or_default();
                result.insert(supplied.clone(), (wing_name, room_display.clone()));
            }
        }
        Ok(result)
    }
}
