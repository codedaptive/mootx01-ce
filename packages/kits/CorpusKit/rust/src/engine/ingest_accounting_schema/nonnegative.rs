use super::malformed;
use crate::error::CorpusKitResult;

pub(super) fn nonnegative(value: i64) -> CorpusKitResult<i64> {
    if value < 0 {
        return Err(malformed("negative ingest-accounting counter"));
    }
    Ok(value)
}
