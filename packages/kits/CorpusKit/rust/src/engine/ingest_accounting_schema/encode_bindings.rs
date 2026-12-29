use super::{append_bytes, check_identity, malformed, CorpusAccountingVersionBinding};
use crate::error::CorpusKitResult;

/// Encode sorted, byte-distinct version identities and opaque codec identities as CIMV v1.
pub(crate) fn encode_bindings(bindings: &[CorpusAccountingVersionBinding]) -> CorpusKitResult<Vec<u8>> {
    let count = u32::try_from(bindings.len()).map_err(|_| malformed("too many version bindings"))?;
    let mut out = b"CIMV\x01".to_vec();
    out.extend_from_slice(&count.to_le_bytes());
    let mut previous = None;
    for binding in bindings {
        check_identity(&binding.model_version, previous)?;
        append_bytes(&mut out, binding.model_version.as_bytes())?;
        append_bytes(&mut out, &binding.codec_identity)?;
        previous = Some(binding.model_version.as_str());
    }
    Ok(out)
}
