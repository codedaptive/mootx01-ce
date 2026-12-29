use super::{append_bytes, check_identity, encode_bindings, malformed, nonnegative, positive, CorpusAccountingSnapshot};
use crate::error::CorpusKitResult;

/// Encode current token identities as CIAT v1; this does not allocate or advance a token.
pub(crate) fn encode_snapshot(snapshot: &CorpusAccountingSnapshot) -> CorpusKitResult<Vec<u8>> {
    nonnegative(snapshot.estate_epoch)?;
    nonnegative(snapshot.estate_revision)?;
    let count = u32::try_from(snapshot.resources.len()).map_err(|_| malformed("too many resources"))?;
    let mut out = b"CIAT\x01".to_vec();
    out.extend_from_slice(&snapshot.estate_epoch.to_le_bytes());
    out.extend_from_slice(&snapshot.estate_revision.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    let mut previous = None;
    for resource in &snapshot.resources {
        check_identity(&resource.model_id, previous)?;
        positive(resource.accounting_epoch)?;
        positive(resource.revision)?;
        append_bytes(&mut out, resource.model_id.as_bytes())?;
        out.extend_from_slice(&resource.accounting_epoch.to_le_bytes());
        out.extend_from_slice(&resource.revision.to_le_bytes());
        append_bytes(&mut out, &encode_bindings(&resource.model_versions)?)?;
        previous = Some(resource.model_id.as_str());
    }
    Ok(out)
}
