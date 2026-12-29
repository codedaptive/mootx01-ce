//! `from_slice`: the receive entry point's decode.

use super::{check, ReceivedDocument};

/// Decodes received bytes: `check`, then `serde_json::from_slice`. Locally
/// staged bytes need no check, because every local encoder
/// (`DerivationIdentity::canonical_data`, `fact_artifact_bytes`) writes
/// through a `serde_json::Map`, which holds each key once; envelopes go
/// through it anyway, because the envelope column holds staged and synced
/// rows alike.
pub(crate) fn from_slice<T: ReceivedDocument>(bytes: &[u8]) -> serde_json::Result<T> {
    check(bytes, T::DOCUMENT)?;
    serde_json::from_slice(bytes)
}
