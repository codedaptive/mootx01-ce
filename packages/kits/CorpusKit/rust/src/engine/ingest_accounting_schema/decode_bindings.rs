use super::{check_identity, CorpusAccountingVersionBinding, FrameReader};
use crate::error::CorpusKitResult;

/// Decode a complete CIMV v1 frame, rejecting unsorted, duplicate or malformed identities.
pub(crate) fn decode_bindings(bytes: &[u8]) -> CorpusKitResult<Vec<CorpusAccountingVersionBinding>> {
    let mut frame = FrameReader { remaining: bytes };
    frame.header(b"CIMV\x01")?;
    // Two length prefixes are the minimum possible entry, even before either payload.
    let count = frame.count(8)?;
    let mut bindings: Vec<CorpusAccountingVersionBinding> = Vec::new();
    for _ in 0..count {
        let model_version = frame.text()?;
        check_identity(model_version, bindings.last().map(|b| b.model_version.as_str()))?;
        bindings.push(CorpusAccountingVersionBinding {
            model_version: model_version.to_string(),
            codec_identity: frame.bytes()?.to_vec(),
        });
    }
    frame.finish()?;
    Ok(bindings)
}
