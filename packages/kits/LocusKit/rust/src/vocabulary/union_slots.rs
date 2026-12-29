use super::ever_accepted_slot;
use substrate_lib::audit_gate::{Column, FieldSlot};

/// Operational + provenance slots (bitset/flag fields carry no value set).
pub fn union_slots() -> Vec<FieldSlot> {
    vec![
        // operational bitmap (cookbook §2.4)
        FieldSlot::with_values(
            Column::Operational,
            0,
            6,
            "capture_channel",
            &[0, 1, 2, 3, 4, 5],
        ),
        FieldSlot::with_values(
            Column::Operational,
            6,
            6,
            "content_kind",
            &[0, 1, 2, 3, 4, 5, 6, 7],
        ),
        FieldSlot::new(Column::Operational, 12, 12, "feature_flags"),
        FieldSlot::new(Column::Operational, 24, 1, "state_extension"),
        FieldSlot::new(Column::Operational, 25, 1, "lineage_clustering"),
        // Bits 26 (is_anomalous), 27 (span_indexed), 28 (facts_extracted) and
        // 29 (facts_rejected) are derived-signal bits their maintenance paths
        // write through direct bitmap updates, outside the write gate; they
        // carry no vocabulary slot.
        // Bit 30 (is_vault_class) is set at capture from the frame, so it has
        // a slot: the sealed capture event records the vault-class mark, and a
        // gated operational write addresses it like any declared field.
        FieldSlot::new(Column::Operational, 30, 1, "vault_class"),
        // Bit 31 (ever_accepted) is set by the drawer state writer as a second
        // write in the same admit (LOCUSKIT_SPEC § S-3 protects the row), so the
        // sealed event records it. Sticky: gated_column_write writes a held
        // bit 31 back as 1, as it does bit 30.
        ever_accepted_slot(),
        // provenance bitmap (cookbook §2.5)
        FieldSlot::with_values(
            Column::Provenance,
            0,
            6,
            "source_type",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
        ),
        FieldSlot::with_values(
            Column::Provenance,
            6,
            6,
            "channel",
            &[0, 1, 2, 3, 4, 5, 6, 7, 8, 15, 16],
        ),
        FieldSlot::with_values(
            Column::Provenance,
            12,
            6,
            "prov_capture_channel",
            &[0, 1, 2, 3, 4, 5],
        ),
        FieldSlot::with_values(Column::Provenance, 18, 6, "confirmation", &[0, 1, 2, 3, 4]),
        FieldSlot::with_values(
            Column::Provenance,
            24,
            6,
            "confidence",
            &[0, 16, 32, 48, 56],
        ),
        FieldSlot::with_values(
            Column::Provenance,
            30,
            6,
            "sensitivity_at_capture",
            &[0, 16, 32, 48],
        ),
        FieldSlot::with_values(
            Column::Provenance,
            36,
            6,
            "enrichment_status",
            &[0, 1, 2, 3, 4],
        ),
    ]
}
