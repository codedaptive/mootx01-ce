// codechi:test zit
use super::*;

fn make_item(operational_bitmap: i64) -> RecallTraceItem {
    RecallTraceItem::new(
        "trace-001",
        "drawer-abc",
        "2024-01-01T00:00:00Z",
        None,
        operational_bitmap,
    )
}

// § 1  Bitmap constant

#[test]
fn flag_used_is_bit_zero() {
    // The constant must equal 1 (2^0). Any other value silently corrupts
    // on-disk data that existing rows carry.
    assert_eq!(RecallTraceItem::FLAG_USED, 1);
}

// § 2  used() accessor

#[test]
fn used_false_when_bitmap_zero() {
    let item = make_item(0);
    assert!(!item.used());
}

#[test]
fn used_true_when_bit_zero_set() {
    let item = make_item(RecallTraceItem::FLAG_USED);
    assert!(item.used());
}

#[test]
fn used_false_when_only_higher_bits_set() {
    // bit 1 only — used must remain false
    let item = make_item(2);
    assert!(!item.used());
}

// § 3  with_used() transformation

#[test]
fn with_used_sets_bit_zero() {
    let item = make_item(0);
    let marked = item.with_used();
    assert!(marked.used());
}

#[test]
fn with_used_preserves_other_bits() {
    // Bit 2 pre-set; with_used must not clear it.
    let item = make_item(0b100);
    let marked = item.with_used();
    assert!(marked.used(), "bit 0 must be set after with_used");
    assert!(marked.operational_bitmap & 0b100 != 0, "bit 2 must survive");
}

#[test]
fn with_used_is_idempotent() {
    let item = make_item(RecallTraceItem::FLAG_USED);
    let again = item.with_used();
    assert!(again.used());
    assert_eq!(again.operational_bitmap, RecallTraceItem::FLAG_USED);
}

#[test]
fn with_used_does_not_mutate_original() {
    let item = make_item(0);
    let _ = item.with_used();
    assert!(!item.used(), "original must remain unchanged");
}

// § 4  Field identity

#[test]
fn fields_round_trip_through_new() {
    let item = RecallTraceItem::new("t-id", "d-target", "2024-06-15T10:30:00Z", Some(0.875), 0);
    assert_eq!(item.id, "t-id");
    assert_eq!(item.target, "d-target");
    assert_eq!(item.recalled_at, "2024-06-15T10:30:00Z");
    assert_eq!(item.score, Some(0.875));
    assert_eq!(item.operational_bitmap, 0);
}

#[test]
fn score_none_round_trips() {
    let item = RecallTraceItem::new("t-nil", "d-nil", "2024-01-01T00:00:00Z", None, 0);
    assert!(item.score.is_none());
}

// § 5  Lane attribution (v15)

#[test]
fn new_defaults_attribution_to_none() {
    let item = make_item(0);
    assert!(item.door.is_none());
    assert!(item.composition.is_none());
    assert!(item.lane_ranks.is_none());
}

#[test]
fn with_attribution_carries_trio_and_with_used_preserves_it() {
    let item = make_item(0).with_attribution(
        Some("memory_search".to_string()),
        Some("unionBest/matrixAware".to_string()),
        Some("{\"locus\":1}".to_string()),
    );
    let marked = item.with_used();
    assert!(marked.used());
    assert_eq!(marked.door.as_deref(), Some("memory_search"));
    assert_eq!(marked.composition.as_deref(), Some("unionBest/matrixAware"));
    assert_eq!(marked.lane_ranks.as_deref(), Some("{\"locus\":1}"));
}

#[test]
fn pack_lane_ranks_golden_pin() {
    // Cross-port pin: both ports must pack the same map to the same string.
    // Lane order is LANE_RANK_ORDER regardless of map iteration order.
    let ranks: std::collections::HashMap<String, i64> = [
        ("dense".to_string(), 2),
        ("locus".to_string(), 3),
        ("hamming".to_string(), 7),
        ("bm25".to_string(), 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(
        RecallTraceItem::pack_lane_ranks(&ranks).as_deref(),
        Some("{\"locus\":3,\"bm25\":1,\"hamming\":7,\"dense\":2}")
    );
}

#[test]
fn pack_lane_ranks_partial_and_empty() {
    let partial: std::collections::HashMap<String, i64> =
        [("dense".to_string(), 2), ("bm25".to_string(), 1)]
            .into_iter()
            .collect();
    assert_eq!(
        RecallTraceItem::pack_lane_ranks(&partial).as_deref(),
        Some("{\"bm25\":1,\"dense\":2}")
    );
    assert!(RecallTraceItem::pack_lane_ranks(&std::collections::HashMap::new()).is_none());
}
