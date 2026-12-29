use super::{Column, FieldSlot};
use super::audit_values::{AUDIT_EXPORTABILITY_VALUES, AUDIT_SENSITIVITY_VALUES, AUDIT_STATE_VALUES, AUDIT_TRUST_VALUES};

/// Substrate-owned slots, universal across every instance and peer
/// (the federation minimum). Adjective layout per cookbook §2.3.
pub fn basis() -> Vec<FieldSlot> {
    vec![
        // Enumerated value sets per cookbook §2.3, derived from the typed
        // constants in audit_values.rs rather than inline integer literals.
        FieldSlot::with_values(Column::Adjective, 0,  6, "state",         AUDIT_STATE_VALUES),
        FieldSlot::with_values(Column::Adjective, 6,  6, "sensitivity",   AUDIT_SENSITIVITY_VALUES),
        FieldSlot::with_values(Column::Adjective, 12, 6, "exportability", AUDIT_EXPORTABILITY_VALUES),
        FieldSlot::with_values(Column::Adjective, 18, 6, "trust",         AUDIT_TRUST_VALUES),
        // flags: a 3-bit bitset at adjective bits 24-26; any value fits the width.
        //   bit 24 = state_extension     (cookbook §2.3)
        //   bit 25 = lineage_clustering  (cookbook §2.3)
        //   bit 26 = dreaming_recalc_required (cookbook §2.3): worklist marker
        //            set by LocusKit's expunge (SubstrateLib's own expunge does
        //            not); no drain clears it. Known divergence (BUG K-628).
        // Per-bit meaning lives at the kit-level accessor (LocusKit's Drawer::dreaming_recalc_required).
        // Bit 27 (sealed) is assigned to seal custody (cookbook § 2.3, § 5.8) and lies outside
        // the gate vocabulary (S-60): no basis slot covers it, so without a consumer union slot
        // there the gate neither validates, sets, clears nor checks it, and admit carries it from
        // `prior` as found (0 on capture). No code in either port writes it (BUG K-571).
        FieldSlot::new(Column::Adjective, 24, 3, "flags"),
    ]
}
