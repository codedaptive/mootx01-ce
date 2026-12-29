use super::{
    check_identity, decode_bindings, nonnegative, positive, CorpusAccountingResourceToken, CorpusAccountingSnapshot,
    FrameReader,
};
use crate::error::CorpusKitResult;

/// Decode a complete CIAT v1 frame, validating each nested CIMV frame without provider decoding.
pub(crate) fn decode_snapshot(bytes: &[u8]) -> CorpusKitResult<CorpusAccountingSnapshot> {
    let mut frame = FrameReader { remaining: bytes };
    frame.header(b"CIAT\x01")?;
    let estate_epoch = nonnegative(frame.int()?)?;
    let estate_revision = nonnegative(frame.int()?)?;
    // Resource identity prefix, two counters, bindings prefix, and a complete empty CIMV header.
    let count = frame.count(33)?;
    let mut resources: Vec<CorpusAccountingResourceToken> = Vec::new();
    for _ in 0..count {
        let model_id = frame.text()?;
        check_identity(model_id, resources.last().map(|r| r.model_id.as_str()))?;
        resources.push(CorpusAccountingResourceToken {
            model_id: model_id.to_string(),
            accounting_epoch: positive(frame.int()?)?,
            revision: positive(frame.int()?)?,
            model_versions: decode_bindings(frame.bytes()?)?,
        });
    }
    frame.finish()?;
    Ok(CorpusAccountingSnapshot { estate_epoch, estate_revision, resources })
}
