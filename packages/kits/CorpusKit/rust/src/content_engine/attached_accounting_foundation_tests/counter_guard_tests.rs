// codechi:test zit
// counter_guard_tests.rs: the revision counter and the maintenance guard's error classes.

use crate::engine::ingest_accounting_schema::{checked_successor, validate_snapshot};
use crate::error::CorpusKitError;
use super::accounting_values::{binding, snapshot, token};
use super::expectations::{expect_decoding, expect_guard};

#[test]
fn counter_and_guard_classification() {
    assert_eq!(checked_successor(0), Ok(1), "zero advances to one");
    assert_eq!(checked_successor(i64::MAX - 1), Ok(i64::MAX), "MAX-1 advances to MAX");
    expect_guard(checked_successor(i64::MAX), "MAX is the maintenance guard");
    assert_ne!(
        checked_successor(i64::MAX).err(),
        Some(CorpusKitError::CounterExhausted),
        "the guard is not the permanent counter refusal"
    );
    expect_decoding(checked_successor(-1), "a negative counter is malformed");

    let guard = CorpusKitError::IngestAccountingMaintenanceRequired;
    assert_eq!(guard.to_string(), "ingest accounting maintenance required");
    assert!(!guard.is_store_busy(), "the guard is not a busy store");
    assert!(!guard.is_permanent_refusal(), "the guard is not permanent");
    assert_ne!(guard, CorpusKitError::CounterExhausted);

    let base = snapshot(vec![token("m", 3, 4, vec![binding("v1", &[1, 2])])]);
    assert_eq!(validate_snapshot(&base, &base.clone()), Ok(()), "identical tokens match");

    let mut moved = base.clone();
    moved.estate_epoch = 2;
    expect_guard(validate_snapshot(&base, &moved), "estate epoch differs");

    let mut moved = base.clone();
    moved.estate_revision = 3;
    expect_guard(validate_snapshot(&base, &moved), "estate revision differs");

    let mut moved = base.clone();
    moved.resources[0].accounting_epoch = 5;
    expect_guard(validate_snapshot(&base, &moved), "resource epoch differs");

    let mut moved = base.clone();
    moved.resources[0].revision = 5;
    expect_guard(validate_snapshot(&base, &moved), "resource revision differs");

    let mut moved = base.clone();
    moved.resources[0].model_versions[0].codec_identity = vec![9];
    expect_guard(validate_snapshot(&base, &moved), "codec identity differs");

    let mut moved = base.clone();
    moved.resources[0].model_versions[0].model_version = "v2".to_string();
    expect_guard(validate_snapshot(&base, &moved), "model version differs");

    let mut moved = base.clone();
    moved.resources.push(token("n", 1, 1, Vec::new()));
    expect_guard(validate_snapshot(&base, &moved), "extra resource");

    let mut moved = base.clone();
    moved.resources.clear();
    expect_guard(validate_snapshot(&base, &moved), "missing resource");

    let composed = "\u{e9}";
    let decomposed = "e\u{301}";
    let composed_base = snapshot(vec![token("m", 3, 4, vec![binding(composed, &[1])])]);
    let decomposed_current = snapshot(vec![token("m", 3, 4, vec![binding(decomposed, &[1])])]);
    expect_guard(
        validate_snapshot(&composed_base, &decomposed_current),
        "Unicode-distinct model version is a mismatch",
    );
    let composed_id = snapshot(vec![token(composed, 3, 4, Vec::new())]);
    let decomposed_id = snapshot(vec![token(decomposed, 3, 4, Vec::new())]);
    expect_guard(
        validate_snapshot(&composed_id, &decomposed_id),
        "Unicode-distinct model id is a mismatch",
    );
}
