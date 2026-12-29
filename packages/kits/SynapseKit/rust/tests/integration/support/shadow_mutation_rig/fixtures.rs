//! Payload and caller-table fixtures, the boundary call and the polling wait.

use super::*;

// MARK: - Fixtures

/// Deterministic binary engram for index i, spread across all four blocks.
pub(crate) fn engram(i: usize) -> Engram {
    let u = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, !u)
}

fn input(model: &str, item: &str, engram_index: usize) -> VectorPayloadInput {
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
pub(crate) fn inputs(model: &str, prefix: &str, seed: usize, count: usize) -> Vec<VectorPayloadInput> {
    (0..count).map(|i| input(model, &format!("{prefix}-{i}"), seed + i)).collect()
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

/// Runs `body` in a boundary on `store` whose errors are `SynapseKitError`.
pub(crate) fn boundary<T>(
    store: &VectorStore,
    body: impl FnOnce(&Arc<dyn RowStore>) -> Result<T, SynapseKitError>,
) -> Result<T, SynapseKitError> {
    store.with_shadow_mutation_transaction(body, |error| error)
}

/// Polls `condition` until it holds or `limit` passes, sleeping 1 ms between
/// checks so the commit worker can run without a competing spin loop.
pub(crate) fn eventually(limit: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + limit;
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    condition()
}
