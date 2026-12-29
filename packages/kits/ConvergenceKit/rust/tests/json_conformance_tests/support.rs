use convergence_kit::{SyncError, SyncValueBox};

pub(super) const OUT_OF_RANGE: &str = "timestamp seconds out of range";

/// Decodes a `timestamp` box whose payload is the given JSON text.
pub(super) fn decode_timestamp(payload: &str) -> Result<SyncValueBox, serde_json::Error> {
    serde_json::from_str::<SyncValueBox>(&format!(r#"{{"kind":"timestamp","payload":{payload}}}"#))
}

/// Extract the structured refusal, failing if conversion accepted the value.
pub(crate) fn refusal_of<T: std::fmt::Debug>(result: Result<T, SyncError>) -> SyncError {
    match result {
        Ok(value) => panic!("out-of-range timestamp was accepted as {value:?}; expected a structured refusal"),
        Err(err @ SyncError::DecodingFailure { .. }) => err,
        Err(other) => panic!("expected DecodingFailure, got {other:?}"),
    }
}

/// Asserts that a refusal is a DecodingFailure whose detail names the range, the same
/// message the wire refuses with.
pub(crate) fn assert_refused_out_of_range(err: &SyncError, name: &str) {
    match err {
        SyncError::DecodingFailure { detail } => assert!(
            detail.contains(OUT_OF_RANGE),
            "{name}: detail was `{detail}`, expected it to contain `{OUT_OF_RANGE}`"
        ),
        other => panic!("{name}: expected DecodingFailure, got {other:?}"),
    }
}
