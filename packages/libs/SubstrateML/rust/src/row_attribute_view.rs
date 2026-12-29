// row_attribute_view.rs
//
// Shared row-replay shape for multi-antecedent mining (Apriori, FCA).
//
// `RowAttributeView` is a pure value type that exposes one row's
// categorical features as a sorted Vec<(field: u8, value: u8)> list —
// the same `Item`-compatible shape association_rule_mining uses, so
// engines built on that primitive can consume both the pairwise
// (MatrixO) and the row-replay (RowAttributeView) inputs without an
// intermediate translation layer.
//
// Input shape: `RowAuditEntry` is the SubstrateML-native audit-entry
// type. GeniusLocusKit converts its `UnifiedAuditEntry` stream into
// `RowAuditEntry` values before calling the factory. Keeping
// `RowAuditEntry` in SubstrateML avoids a layering inversion
// (SubstrateML is below GeniusLocusKit; it cannot import GLK types).
//
// Extraction rules (cookbook §5.3 / §6.1):
//
//   RowAuditValue::Bitmap(v) — each set bit at position p (0..63)
//     becomes one attribute: field = fieldPath vocab index,
//     value = p (bit position). Mirrors F-matrix bit-decomposition
//     from applyCapture.
//
//   RowAuditValue::Integer(n) — one attribute: field = fieldPath
//     vocab index, value = (n & 0xFF) as u8. Low byte only.
//
//   RowAuditValue::Null — dropped (no categorical content).
//
// The shared vocabulary is built once per `from(audit_entries)` call
// by collecting all distinct field_path strings, sorting
// alphabetically, and assigning indices 0..min(N-1, 63). The
// vocabulary is NOT embedded in the returned views; it is an
// implementation detail of the factory. Callers that need consistent
// cross-call vocabularies should merge their entry lists before
// calling.

//
// This root is over 150 lines only because of its inline tests.

mod build_vocab;
mod project_attributes;
mod row_attribute_view_impl;
mod row_audit_entry;
mod row_audit_entry_impl;
mod row_audit_value;
mod uuid_string;

pub use row_audit_entry::RowAuditEntry;
pub use row_audit_value::RowAuditValue;

#[cfg(test)]
use substrate_types::HLC;

// ---------------------------------------------------------------------------
// RowAttributeView
// ---------------------------------------------------------------------------

/// One row's categorical features in the flat `(field, value)` shape
/// used by `apriori_mining` and `formal_concept_analysis`.
///
/// Produced by `RowAttributeView::from(audit_entries)` or by direct
/// construction for tests and for engines that derive views from
/// sources other than the audit log.
///
/// Attribute ordering is sorted ascending by `(field, value)` for
/// deterministic equality, hashing, and itemset operations across languages.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RowAttributeView {
    /// The row this view describes (u128, UUID-sized).
    pub row_id: u128,

    /// The storage tier this row came from (raw string value).
    pub tier: String,

    /// Sorted `(field, value)` attribute pairs for this row.
    ///
    /// `field` is a per-factory vocabulary index (0..63) over
    /// distinct field_path strings in the input batch.
    ///
    /// `value` is either a bitmap bit-position (0..63) for
    /// `Bitmap` fields or the low byte of an `Integer` value.
    pub attributes: Vec<(u8, u8)>,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn hlc(physical_ms: i64) -> HLC {
        HLC::new(physical_ms, 0, 0)
    }

    fn entry(
        row_id: u128,
        tier: &str,
        field_path: &str,
        physical: i64,
        value: RowAuditValue,
    ) -> RowAuditEntry {
        RowAuditEntry::new(row_id, tier, field_path, hlc(physical), value)
    }

    // MARK: - Empty input

    #[test]
    fn empty_input_produces_empty_views() {
        let views = RowAttributeView::from(&[]);
        assert!(views.is_empty());
    }

    // MARK: - Single bitmap entry

    #[test]
    fn single_bitmap_entry_produces_one_view() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_0001u128;
        let e = entry(id, "locus", "alpha", 1000, RowAuditValue::Bitmap(0b0101)); // bits 0, 2
        let views = RowAttributeView::from(&[e]);

        assert_eq!(views.len(), 1);
        let v = &views[0];
        assert_eq!(v.row_id, id);
        assert_eq!(v.tier, "locus");
        // Bit 0 and bit 2 → values 0 and 2 on field 0 ("alpha" is only field_path)
        assert_eq!(v.attributes, vec![(0, 0), (0, 2)]);
    }

    // MARK: - Single integer entry

    #[test]
    fn single_integer_entry_produces_one_view() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_0002u128;
        let e = entry(id, "locus", "beta", 1000, RowAuditValue::Integer(42));
        let views = RowAttributeView::from(&[e]);

        assert_eq!(views.len(), 1);
        let v = &views[0];
        assert_eq!(v.row_id, id);
        // field 0 ("beta"), value 42
        assert_eq!(v.attributes, vec![(0, 42)]);
    }

    // MARK: - Null entry dropped

    #[test]
    fn null_entry_produces_no_view() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_0003u128;
        let e = entry(id, "locus", "gamma", 1000, RowAuditValue::Null);
        let views = RowAttributeView::from(&[e]);
        assert!(views.is_empty());
    }

    // MARK: - Bitmap bit extraction

    #[test]
    fn bitmap_bit_extraction_matches_expected_items() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_0004u128;
        // 0b10010001 → bits 0, 4, 7
        let e = entry(id, "locus", "flags", 1000, RowAuditValue::Bitmap(0b10010001));
        let views = RowAttributeView::from(&[e]);

        assert_eq!(views.len(), 1);
        // field 0 ("flags"), values 0, 4, 7
        assert_eq!(views[0].attributes, vec![(0, 0), (0, 4), (0, 7)]);
    }

    #[test]
    fn zero_bitmap_produces_no_view() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_0005u128;
        let e = entry(id, "locus", "empty", 1000, RowAuditValue::Bitmap(0));
        let views = RowAttributeView::from(&[e]);
        assert!(views.is_empty());
    }

    // MARK: - Integer low-byte flows through

    #[test]
    fn integer_low_byte_flows_through() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_0006u128;
        // 0x1FF → low byte = 0xFF
        let e = entry(id, "locus", "status", 1000, RowAuditValue::Integer(0x1FF));
        let views = RowAttributeView::from(&[e]);

        assert_eq!(views.len(), 1);
        assert_eq!(views[0].attributes, vec![(0, 0xFF)]);
    }

    // MARK: - Bundling by (tier, row_id)

    #[test]
    fn different_row_ids_produce_separate_views() {
        let id1 = 0x0000_0000_0000_0000_0000_0000_0000_0007u128;
        let id2 = 0x0000_0000_0000_0000_0000_0000_0000_0008u128;
        let entries = vec![
            entry(id1, "locus", "x", 1000, RowAuditValue::Integer(1)),
            entry(id2, "locus", "x", 1000, RowAuditValue::Integer(2)),
        ];
        let views = RowAttributeView::from(&entries);
        assert_eq!(views.len(), 2);
        let ids: std::collections::HashSet<u128> = views.iter().map(|v| v.row_id).collect();
        assert!(ids.contains(&id1));
        assert!(ids.contains(&id2));
    }

    #[test]
    fn different_tiers_produce_separate_views() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_0009u128;
        let entries = vec![
            entry(id, "locus", "x", 1000, RowAuditValue::Integer(1)),
            entry(id, "rag",   "x", 1000, RowAuditValue::Integer(2)),
        ];
        let views = RowAttributeView::from(&entries);
        assert_eq!(views.len(), 2);
        let tiers: std::collections::HashSet<&str> = views.iter().map(|v| v.tier.as_str()).collect();
        assert!(tiers.contains("locus"));
        assert!(tiers.contains("rag"));
    }

    #[test]
    fn same_row_merged_into_one_view() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_000Au128;
        // Two fields for the same row
        let entries = vec![
            entry(id, "locus", "a", 1000, RowAuditValue::Integer(1)),
            entry(id, "locus", "b", 1000, RowAuditValue::Integer(2)),
        ];
        let views = RowAttributeView::from(&entries);
        assert_eq!(views.len(), 1);
        // vocabulary: ["a", "b"] → field 0, 1
        assert_eq!(views[0].attributes, vec![(0, 1), (1, 2)]);
    }

    // MARK: - Latest-HLC deduplication

    #[test]
    fn latest_hlc_entry_wins_per_field_path() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_000Bu128;
        let entries = vec![
            RowAuditEntry::new(id, "locus", "x", HLC::new(100, 0, 0), RowAuditValue::Integer(10)),
            RowAuditEntry::new(id, "locus", "x", HLC::new(200, 0, 0), RowAuditValue::Integer(20)), // newer wins
            RowAuditEntry::new(id, "locus", "x", HLC::new(150, 0, 0), RowAuditValue::Integer(15)),
        ];
        let views = RowAttributeView::from(&entries);
        assert_eq!(views.len(), 1);
        // hlc(200) wins → value 20
        assert_eq!(views[0].attributes, vec![(0, 20)]);
    }

    // MARK: - Vocabulary ordering

    #[test]
    fn field_path_vocabulary_is_alphabetical() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_000Cu128;
        let entries = vec![
            entry(id, "locus", "zzz", 1000, RowAuditValue::Integer(3)),
            entry(id, "locus", "aaa", 1000, RowAuditValue::Integer(1)),
            entry(id, "locus", "mmm", 1000, RowAuditValue::Integer(2)),
        ];
        let views = RowAttributeView::from(&entries);
        assert_eq!(views.len(), 1);
        // vocab: ["aaa"=0, "mmm"=1, "zzz"=2] → attrs (0,1), (1,2), (2,3)
        assert_eq!(views[0].attributes, vec![(0, 1), (1, 2), (2, 3)]);
    }

    // MARK: - Output ordering

    #[test]
    fn output_sorted_by_tier_then_row_id() {
        // Use UUID-shaped u128 values with known string ordering.
        // UUID string format: xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx
        // These IDs are big-endian encoded so the sort on UUID string
        // matches numeric order.
        let id_a: u128 = 0x00000000_0000_0000_0000_000000000001;
        let id_b: u128 = 0x00000000_0000_0000_0000_000000000002;
        let entries = vec![
            entry(id_b, "locus", "x", 1000, RowAuditValue::Integer(2)),
            entry(id_a, "rag",   "x", 1000, RowAuditValue::Integer(4)),
            entry(id_a, "locus", "x", 1000, RowAuditValue::Integer(1)),
        ];
        let views = RowAttributeView::from(&entries);
        assert_eq!(views.len(), 3);
        // Sort: tier "locus" < "rag"; within "locus", id_a < id_b
        assert_eq!(views[0].row_id, id_a);
        assert_eq!(views[0].tier, "locus");
        assert_eq!(views[1].row_id, id_b);
        assert_eq!(views[1].tier, "locus");
        assert_eq!(views[2].row_id, id_a);
        assert_eq!(views[2].tier, "rag");
    }

    // MARK: - Mixed field types

    #[test]
    fn mixed_bitmap_and_integer_fields_produce_combined_attributes() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_000Du128;
        let entries = vec![
            entry(id, "locus", "flags",  1000, RowAuditValue::Bitmap(0b0011)), // bits 0, 1
            entry(id, "locus", "status", 1000, RowAuditValue::Integer(7)),
        ];
        let views = RowAttributeView::from(&entries);
        assert_eq!(views.len(), 1);
        // vocab: ["flags"=0, "status"=1]
        // flags → (0,0), (0,1); status → (1,7)
        assert_eq!(views[0].attributes, vec![(0, 0), (0, 1), (1, 7)]);
    }

    // MARK: - RowAttributeView::new sorts attributes

    #[test]
    fn new_constructor_sorts_attributes() {
        let id = 0x0000_0000_0000_0000_0000_0000_0000_000Eu128;
        let view = RowAttributeView::new(id, "locus", vec![(2, 5), (0, 3), (1, 1), (0, 1)]);
        // Expected sort: (0,1), (0,3), (1,1), (2,5)
        assert_eq!(view.attributes, vec![(0, 1), (0, 3), (1, 1), (2, 5)]);
    }
}
