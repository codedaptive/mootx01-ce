use super::tunnel_retirement_slot;
use substrate_lib::audit_gate::{Column, FieldSlot};

/// Tunnel-only slots (LOCUSKIT_SPEC § 5, Audited tunnel insert and unretire).
/// Drawer capture-channel and provenance fields overlap these bits with different meanings.
pub(crate) fn tunnel_slots() -> Vec<FieldSlot> {
    vec![
        FieldSlot::with_values(Column::Operational, 0, 3, "direction", &[0, 1, 2, 3]),
        FieldSlot::with_values(Column::Operational, 3, 3, "lifecycle", &[0, 1, 2, 3]),
        FieldSlot::with_values(Column::Operational, 6, 3, "origin_class", &[0, 1, 2, 3, 4]),
        FieldSlot::with_values(Column::Operational, 9, 3, "strength", &[0, 2, 4, 6]),
        FieldSlot::new(Column::Operational, 12, 1, "has_inverse"),
        tunnel_retirement_slot(),
        FieldSlot::new(Column::Operational, 14, 1, "is_endorsed"),
        FieldSlot::new(Column::Operational, 15, 1, "is_contested"),
        FieldSlot::new(Column::Provenance, 0, 1, "is_dreamed"),
    ]
}
