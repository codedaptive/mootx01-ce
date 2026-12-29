use substrate_lib::audit_gate::{Column, FieldSlot};

/// The ever-accepted mark, operational bit 31
/// (`DrawerFeatureFlags::EVER_ACCEPTED`, LOCUSKIT_SPEC § operationalBitmap bit
/// 31). Named so the drawer state writer and `gated_column_write` address the
/// same declared slot.
pub fn ever_accepted_slot() -> FieldSlot {
    FieldSlot::new(Column::Operational, 31, 1, "ever_accepted")
}
