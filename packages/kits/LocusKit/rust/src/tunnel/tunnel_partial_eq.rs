use super::Tunnel;

impl PartialEq for Tunnel {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
            && self.source_wing == other.source_wing
            && self.source_room == other.source_room
            && self.source_drawer_id == other.source_drawer_id
            && self.target_wing == other.target_wing
            && self.target_room == other.target_room
            && self.target_drawer_id == other.target_drawer_id
            && self.label == other.label
            && self.kind == other.kind
            && self.adjective_bitmap == other.adjective_bitmap
            && self.operational_bitmap == other.operational_bitmap
            && self.provenance_bitmap == other.provenance_bitmap
            && self.added_by == other.added_by
            && self.filed_at == other.filed_at
            && self.tombstoned_at == other.tombstoned_at
            && self.removed_by_batch == other.removed_by_batch
            && self.order_key.map(f64::to_bits) == other.order_key.map(f64::to_bits)
            && self.ext == other.ext
    }
}
