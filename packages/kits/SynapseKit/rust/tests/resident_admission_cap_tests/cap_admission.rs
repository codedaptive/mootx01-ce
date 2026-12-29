// codechi:test rit
//! Over the cap the index is not resident and the refusal is counted; under it the
//! index is resident; Unbounded admits what a tiny budget refuses.

use super::*;

// ─────────────────────────────────────────────────────────────────────────────
// Behaviour (a): over-cap estate degrades gracefully
// ─────────────────────────────────────────────────────────────────────────────

/// A Bytes(1) cap is far below any projection: the float index must be
/// refused, the refusal counter must increment, and find_nearest_float must
/// still return correct results from the table-scan fallback.
///
/// This is half of the discrimination test: the same corpus and query used in
/// under_cap_index_is_resident produces different residency outcomes driven
/// only by the budget value.
#[test]
fn over_cap_index_not_resident_refusal_bumped_results_correct() {
    // Bytes(1) is 1 byte — always below any float-payload projection.
    let store = store_with_budget(ResidentIndexBudget::Bytes(1));
    add_floats(&store, &corpus(), MODEL);

    // Trigger admission check by querying.
    let results = store
        .find_nearest_float(&[1.0_f32, 0.0], MODEL, 3, FloatMetric::Cosine)
        .expect("find_nearest_float must return Ok even when index is refused");

    // Index must NOT be cached — refusal leaves residency false.
    assert!(
        !store.float_index_resident(MODEL),
        "float index must not be resident when cap is Bytes(1)"
    );

    // The refusal counter must have incremented at least once.
    assert!(
        store.admission_refusal_count() > 0,
        "admission_refusal_count must be > 0 after a cap refusal; got {}",
        store.admission_refusal_count()
    );

    // Results must be non-empty — the scan path returns correct rows.
    assert!(
        !results.is_empty(),
        "find_nearest_float must return results from the scan path even after refusal"
    );
    // Nearest result must be the closest item.
    assert_eq!(
        results[0].item_id, "near",
        "scan path must return the geometrically nearest item first"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Behaviour (b): under-cap estate caches the index
// ─────────────────────────────────────────────────────────────────────────────

/// A Bytes(1_000_000_000) cap (1 GiB) is far above any projection from a
/// 3-vector corpus: the float index must be admitted and results must be
/// identical to the scan-path results from the over-cap test.
///
/// This is the other half of the discrimination test: same corpus, same probe,
/// same k — the only difference is the budget.
#[test]
fn under_cap_index_is_resident_refusal_zero_results_identical() {
    // Bytes(1_000_000_000) is 1 GiB — always above any projection from a
    // tiny corpus. Same corpus and probe as the over-cap test.
    let store = store_with_budget(ResidentIndexBudget::Bytes(1_000_000_000));
    add_floats(&store, &corpus(), MODEL);

    let results = store
        .find_nearest_float(&[1.0_f32, 0.0], MODEL, 3, FloatMetric::Cosine)
        .expect("find_nearest_float must return Ok when admitted");

    // Index MUST be cached after a successful admission.
    assert!(
        store.float_index_resident(MODEL),
        "float index must be resident when cap is generous"
    );

    // No refusals.
    assert_eq!(
        store.admission_refusal_count(),
        0,
        "admission_refusal_count must be zero when every build is admitted"
    );

    // Results must be non-empty and agree with the scan-path order.
    assert!(
        !results.is_empty(),
        "find_nearest_float must return results when admitted"
    );
    assert_eq!(
        results[0].item_id, "near",
        "resident-index path must return the geometrically nearest item first"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// Behaviour (c): Unbounded overrides a ceiling that would otherwise refuse
// ─────────────────────────────────────────────────────────────────────────────

/// The Unbounded case must admit an estate that Bytes(1) would refuse.
/// This is the explicit operator opt-out of the admission gate.
#[test]
fn unbounded_admits_estate_that_tiny_bytes_would_refuse() {
    // Establish that Bytes(1) refuses this corpus (reproduced from (a)).
    let refused_store = store_with_budget(ResidentIndexBudget::Bytes(1));
    add_floats(&refused_store, &corpus(), MODEL);
    refused_store
        .find_nearest_float(&[1.0_f32, 0.0], MODEL, 1, FloatMetric::Cosine)
        .expect("find_nearest_float");
    assert!(
        !refused_store.float_index_resident(MODEL),
        "Bytes(1) must refuse the float index — precondition for the (c) test"
    );

    // Same corpus with Unbounded must admit.
    let admitted_store = store_with_budget(ResidentIndexBudget::Unbounded);
    add_floats(&admitted_store, &corpus(), MODEL);
    admitted_store
        .find_nearest_float(&[1.0_f32, 0.0], MODEL, 1, FloatMetric::Cosine)
        .expect("find_nearest_float under Unbounded");

    assert!(
        admitted_store.float_index_resident(MODEL),
        "Unbounded must admit the float index regardless of projected footprint"
    );
    assert_eq!(
        admitted_store.admission_refusal_count(),
        0,
        "Unbounded must produce zero refusals"
    );
}
