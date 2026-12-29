//! The span-debt census: a full batch subtracts what it paid, a short batch
//! counts fresh.

use genius_locus_kit::brain::duty_queue::DutyKind;

use super::support::{open_estate, NOW};

// 200 SQLite captures and repeated 16-drawer span-duty batches prove debt census behavior.
#[test]
fn a_full_span_batch_subtracts_what_it_paid_and_a_short_one_counts() {
    let (dir, registry) = open_estate(200);
    let handle = registry.default.handle;
    let mut coord = registry.coord.lock().unwrap();
    coord.provision_encoder_batch(&handle, 16).unwrap();
    // The captured drawers plus any hint drawers the open seeded.
    let estate = coord.estate_for(&handle).unwrap().clone();
    let owed = estate.count_span_index_debt().unwrap();
    coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();
    let first = coord.drain_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();
    assert_eq!(first.units_paid, 16);
    // The first answer is a fresh count: the drawers still owed, plus one
    // when the container centroids are owed a fold.
    let counted = first.remaining_debt;
    assert!(counted >= owed - 16 && counted <= owed - 16 + 1, "fresh count {counted} of {owed} owed");

    // Pay four drawers behind the census's back: the span bit is written
    // without an audit event, so only a fresh count would see them.
    for drawer in estate.span_index_debt_batch(4, None).unwrap() { estate.set_span_indexed_at(&drawer.id, NOW).unwrap(); }
    coord.enqueue_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();
    let second = coord.drain_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();
    assert_eq!(second.units_paid, 16);
    assert_eq!(second.remaining_debt, counted - 16, "a full batch subtracts what it paid; it does not count");
    assert_eq!(estate.count_span_index_debt().unwrap(), owed - 36);

    // The drain carries on until a batch comes back short, which counts
    // fresh, settles the centroids and ends the drain.
    let mut batches = 2;
    loop {
        let report = coord.drain_duty(&handle, DutyKind::SpanEncode, NOW).unwrap();
        batches += 1;
        if report.remaining_debt == 0 || batches == 32 { break; }
    }
    assert_eq!(estate.count_span_index_debt().unwrap(), 0);
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::SpanEncode, NOW).unwrap(), 0, "settled in {batches} batches");
    drop(coord);
    drop(registry);
}
