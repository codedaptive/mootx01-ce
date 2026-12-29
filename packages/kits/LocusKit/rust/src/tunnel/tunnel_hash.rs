use super::Tunnel;

impl std::hash::Hash for Tunnel {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
        self.source_wing.hash(state);
        self.source_room.hash(state);
        self.source_drawer_id.hash(state);
        self.target_wing.hash(state);
        self.target_room.hash(state);
        self.target_drawer_id.hash(state);
        self.label.hash(state);
        self.kind.hash(state);
        self.adjective_bitmap.hash(state);
        self.operational_bitmap.hash(state);
        self.provenance_bitmap.hash(state);
        self.added_by.hash(state);
        self.filed_at.hash(state);
        self.tombstoned_at.hash(state);
        self.removed_by_batch.hash(state);
        self.order_key.map(f64::to_bits).hash(state);
        self.ext.hash(state);
    }
}
