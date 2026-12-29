//! Tunnel row decoding and the batched tunnel read chunk bound.
use super::*;

/// Endpoint spellings per statement in the batched tunnel reads. Matches the
/// Swift chunk bound, whose OR predicates must stay below SQLite's expression
/// depth limit (1000). Expansion happens first, so UUIDs can span more chunks.
pub(super) const BATCHED_TUNNEL_ENDPOINT_CHUNK: usize = 128;

pub(super) fn tunnel_from_row(row: &StorageRow) -> Tunnel {
    Tunnel {
        id: string_value_of(row.get("id")),
        source_wing: string_value_of(row.get("sourceWing")),
        source_room: string_value_of(row.get("sourceRoom")),
        source_drawer_id: opt_string_value_of(row.get("sourceDrawerId")),
        target_wing: string_value_of(row.get("targetWing")),
        target_room: string_value_of(row.get("targetRoom")),
        target_drawer_id: opt_string_value_of(row.get("targetDrawerId")),
        label: string_value_of(row.get("label")),
        kind: TunnelKind::from_raw(i64_value_of(row.get("kind_id"))),
        adjective_bitmap: i64_value_of(row.get("adjectiveBitmap")),
        operational_bitmap: i64_value_of(row.get("operationalBitmap")),
        provenance_bitmap: i64_value_of(row.get("provenanceBitmap")),
        added_by: string_value_of(row.get("addedBy")),
        filed_at: i64_value_of(row.get("filedAt")),
        tombstoned_at: opt_int_value_of(row.get("tombstonedAt")),
        removed_by_batch: opt_string_value_of(row.get("removedByBatch")),
        order_key: opt_float_value_of(row.get("order_key")),
        // SQLite read-back primitive decode: json columns come back as
        // Json (BLOB storage), but legacy TEXT writes and the InMemory
        // backend can surface Text — tolerate both (house discipline).
        ext: opt_json_string_of(row.get("ext")),
    }
}
