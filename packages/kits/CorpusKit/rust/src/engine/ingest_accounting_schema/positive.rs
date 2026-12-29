use super::malformed;
use crate::error::CorpusKitResult;

pub(super) fn positive(value: i64) -> CorpusKitResult<i64> {
    if value <= 0 {
        return Err(malformed("nonpositive ingest-accounting counter"));
    }
    Ok(value)
}
