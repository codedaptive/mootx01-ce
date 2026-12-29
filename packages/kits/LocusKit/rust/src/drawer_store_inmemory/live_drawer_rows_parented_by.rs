//! Room node ids in a wing and the live drawers parented by node ids.
use super::*;

impl DrawerStoreCore {
    // ------------------------------------------------------------------
    // Node-tree helpers
    //
    // Query the nodes table directly through the shared Storage to resolve
    // wing/room names ↔ node IDs.
    // ------------------------------------------------------------------

    /// All room node IDs under a wing identified by display name.
    ///
    /// Finds the active wing node (depth=1) by lookup_name, then returns
    /// the IDs of all active room nodes (depth=2) under it.
    pub(super) fn room_node_ids_in_wing(&self, wing: &str) -> Result<Vec<String>, LocusKitError> {
        let wing_lookup = Node::normalize_lookup_name(wing);
        let row_store = self.storage.row_store();
        let wing_rows = row_store
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "lookup_name"),
                        TypedValue::Text(wing_lookup),
                    ),
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "depth"),
                        TypedValue::Int(1),
                    ),
                    StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                ])),
                &[],
                Some(1),
                None,
            )
            .map_err(LocusKitError::Storage)?;
        let wing_id = match wing_rows.first() {
            Some(row) => string_value_of(row.get("id")),
            None => return Ok(Vec::new()),
        };
        let room_rows = row_store
            .query(
                T_NODES,
                Some(&StoragePredicate::And(vec![
                    text_id_eq(Column::new(T_NODES, "parent_id"), &wing_id),
                    StoragePredicate::Eq(
                        Column::new(T_NODES, "depth"),
                        TypedValue::Int(2),
                    ),
                    StoragePredicate::IsNull(Column::new(T_NODES, "tombstoned_hlc")),
                ])),
                &[],
                None,
                None,
            )
            .map_err(LocusKitError::Storage)?;
        Ok(room_rows.iter().map(|r| string_value_of(r.get("id"))).collect())
    }

    /// How many non-tombstoned drawers are filed under any of `parents`, each
    /// parent asked for in both stored spellings (`id_spelling_values`),
    /// `IN_LIST_CHUNK_SIZE` spellings per statement. The spellings are
    /// deduplicated, so a drawer is counted once.
    pub(super) fn count_live_drawers_parented_by(&self, parents: &[String]) -> Result<i64, LocusKitError> {
        let values = id_spelling_values(parents);
        let live = StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt"));
        let rows = persistence_kit::query_in_chunks(
            &*self.storage.row_store(),
            T_DRAWERS,
            &Column::new(T_DRAWERS, "parent_node_id"),
            &values,
            Some(&live),
        )
        .map_err(LocusKitError::Storage)?;
        Ok(rows.len() as i64)
    }

    /// The non-tombstoned drawer rows filed under any of `parents` (rooms and
    /// the chests under them, ADR-026), in the room read's order:
    /// `eventTime`, `content`, then `id`.
    ///
    /// Three-column stable sort: content is content-stable and deterministic
    /// per seed; id is the TEXT primary key, portable across all backends.
    ///
    /// Id rule: ids compare case-insensitively (`room_read_id_cmp`). Rust stores
    /// ids lower case and Swift upper case, and a store can hold both (LOCUSKIT_SPEC
    /// § ID binding), so both ports return the same sequence for the same rows.
    /// SQL cannot fold case in an `OrderClause`, so the statement orders by the
    /// stored bytes (the case-insensitive order whenever the store holds one
    /// spelling) and the rows are then always sorted in memory, which also merges
    /// the chunks.
    ///
    /// A subtree holds one container per `chest_placement::FILL` drawers, so
    /// a very large wing can name more parents than one statement binds.
    /// Then the parents are read half an `IN_LIST_CHUNK_SIZE` per statement
    /// (each in both stored spellings) and the rows are merged into the same
    /// order in memory.
    pub(super) fn live_drawer_rows_parented_by(&self, parents: &[String]) -> Result<Vec<StorageRow>, LocusKitError> {
        let order = [
            OrderClause::new(Column::new(T_DRAWERS, "eventTime"), OrderDirection::Ascending),
            OrderClause::new(Column::new(T_DRAWERS, "content"), OrderDirection::Ascending),
            OrderClause::new(Column::new(T_DRAWERS, "id"), OrderDirection::Ascending),
        ];
        // Half a chunk of parents per statement: `text_id_in` binds each
        // parent in both stored spellings, so a statement stays within
        // `IN_LIST_CHUNK_SIZE` values. Parents are deduplicated by `id_key`,
        // so two spellings of one UUID become one parent; otherwise they could
        // land in different chunks and return that parent's rows twice.
        let mut distinct: Vec<String> = parents.iter().map(|p| id_key(p)).collect();
        distinct.sort();
        distinct.dedup();
        let per_statement = (persistence_kit::IN_LIST_CHUNK_SIZE / 2).max(1);
        let row_store = self.storage.row_store();
        let mut rows: Vec<StorageRow> = Vec::new();
        for chunk in distinct.chunks(per_statement) {
            let predicate = StoragePredicate::all(vec![
                text_id_in(Column::new(T_DRAWERS, "parent_node_id"), chunk),
                StoragePredicate::IsNull(Column::new(T_DRAWERS, "tombstonedAt")),
            ]);
            let (part, _skipped) = row_store
                .query_skip_corrupt(T_DRAWERS, Some(&predicate), &order, None, None)
                .map_err(LocusKitError::Storage)?;
            rows.extend(part);
        }
        // Always sorted in memory: the id key folds case, which the SQL order
        // above cannot, and the same pass merges the chunks of a large wing.
        rows.sort_by(|a, b| {
            ["eventTime", "content"]
                .iter()
                .map(|name| order_key_cmp(a.get(name), b.get(name)))
                .find(|o| o.is_ne())
                .unwrap_or_else(|| room_read_id_cmp(&string_value_of(a.get("id")), &string_value_of(b.get("id"))))
        });
        Ok(rows)
    }
}
