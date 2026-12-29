use super::malformed;
use crate::error::CorpusKitResult;

pub(super) fn append_bytes(out: &mut Vec<u8>, bytes: &[u8]) -> CorpusKitResult<()> {
    let length = u32::try_from(bytes.len()).map_err(|_| malformed("accounting field exceeds u32"))?;
    out.try_reserve(bytes.len().checked_add(4).ok_or_else(|| malformed("frame size overflow"))?)
        .map_err(|_| malformed("accounting frame allocation failed"))?;
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}
