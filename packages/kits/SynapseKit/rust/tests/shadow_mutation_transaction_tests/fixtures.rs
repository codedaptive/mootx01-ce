//! Payload, caller-table and assertion fixtures the behaviour files share.

use super::*;

// MARK: - Fixtures

/// Deterministic binary engram for index i, spread across all four blocks.
pub(super) fn engram(i: usize) -> Engram {
    let u = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, !u)
}

pub(super) fn input(model: &str, item: &str, engram_index: usize) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&engram(engram_index)),
        model_id: model.to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: FILED_AT,
    }
}

/// `count` binary rows `<prefix>-<i>` storing engrams `seed + i`.
pub(super) fn inputs(model: &str, prefix: &str, seed: usize, count: usize) -> Vec<VectorPayloadInput> {
    (0..count).map(|i| input(model, &format!("{prefix}-{i}"), seed + i)).collect()
}

/// A deterministic 4-dimensional float vector, distinct per seed.
pub(super) fn float_vector(seed: usize) -> Vec<f32> {
    let s = seed as f32 + 1.0;
    vec![(s * 0.37).sin(), (s * 0.91).cos(), ((s + 3.0) * 0.13).sin(), ((s + 7.0) * 0.57).cos()]
}

/// `count` float rows `<prefix>-<i>` storing `float_vector(seed + i)`.
pub(super) fn float_inputs(model: &str, prefix: &str, seed: usize, count: usize) -> Vec<VectorPayloadInput> {
    (0..count)
        .map(|i| VectorPayloadInput {
            payload: VectorPayload::from_f32(&float_vector(seed + i)),
            ..input(model, &format!("{prefix}-{i}"), 0)
        })
        .collect()
}

/// Payload bytes of `count` binary rows.
pub(super) fn binary_bytes(count: usize) -> i64 {
    (count * input(MODEL, "size", 0).payload.bytes.len()) as i64
}

pub(super) fn claim_key() -> VectorRepresentationKey {
    VectorRepresentationKey::new(MODEL, "1.0.0", 0)
}

/// The caller's own table: a token row the caller compares and advances inside the boundary.
pub(super) fn caller_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "ShadowMutationTransactionTestKit",
        1,
        vec![TableDeclaration::new(
            CALLER_TABLE,
            vec![ColumnDeclaration::text("name"), ColumnDeclaration::int("value")],
            vec!["name".to_string()],
        )],
    )
}

pub(super) fn token_values(name: &str, value: i64) -> Row {
    BTreeMap::from([
        ("name".to_string(), TypedValue::Text(name.to_string())),
        ("value".to_string(), TypedValue::Int(value)),
    ])
}

pub(super) fn token_key() -> Vec<String> {
    vec!["name".to_string()]
}

/// Advances the caller token through `rows`.
pub(super) fn advance_token(rows: &Arc<dyn RowStore>, value: i64) -> StorageResult<()> {
    rows.upsert(CALLER_TABLE, token_values(TOKEN, value), &token_key()).map(drop)
}

/// The error a caller body returns to abandon its boundary (`SynapseKitError` is not `Clone`).
pub(super) fn caller_abort() -> SynapseKitError {
    SynapseKitError::InvalidPayload("caller abort".to_string())
}

pub(super) fn store_unavailable(error: StorageError) -> SynapseKitError {
    SynapseKitError::StoreUnavailable(error.to_string())
}

pub(super) fn put<T>(slot: &Slot<T>, value: T) {
    *slot.lock().expect("slot lock") = Some(value);
}

pub(super) fn taken<T>(slot: &Slot<T>) -> Option<T> {
    slot.lock().expect("slot lock").take()
}

pub(super) fn on_worker() -> bool {
    std::thread::current().name() == Some(WORKER_THREAD)
}

/// Runs `body` in a boundary on `store` whose errors are `SynapseKitError`.
pub(super) fn boundary<T>(
    store: &VectorStore,
    body: impl FnOnce(&Arc<dyn RowStore>) -> Result<T, SynapseKitError>,
) -> Result<T, SynapseKitError> {
    store.with_shadow_mutation_transaction(body, |error| error)
}

pub(super) fn assert_refused_rollback<T>(outcome: Result<T, SynapseKitError>, case: &str) {
    match outcome {
        Err(error) => assert_eq!(
            error,
            SynapseKitError::InvalidPayload(REFUSED_ROLLBACK.to_string()),
            "{case}: a refused session operation rolls the boundary back"
        ),
        Ok(_) => panic!("{case}: a refused session operation must roll the boundary back"),
    }
}

pub(super) fn assert_invalid_payload<T: std::fmt::Debug>(result: &Result<T, SynapseKitError>, case: &str) {
    assert!(
        matches!(result, Err(SynapseKitError::InvalidPayload(_))),
        "{case}: expected InvalidPayload, got {result:?}"
    );
}

pub(super) fn assert_busy<T: std::fmt::Debug>(result: &Result<T, SynapseKitError>, case: &str) {
    match result {
        Err(error) => assert_eq!(error, &SynapseKitError::StoreUnavailable(BUSY.to_string()), "{case}"),
        Ok(value) => panic!("{case}: an ordinary entry must be refused while a boundary is open, got {value:?}"),
    }
}
