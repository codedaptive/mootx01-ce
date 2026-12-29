use substrate_lib::audit_gate::{Column, FieldSlot};

/// The isolated retirement flag; unretire addresses no other legacy bits.
pub(crate) fn tunnel_retirement_slot() -> FieldSlot {
    FieldSlot::new(Column::Operational, 13, 1, "is_retired")
}
