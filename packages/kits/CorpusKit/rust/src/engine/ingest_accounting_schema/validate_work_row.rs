use super::{bitmap, canonical_chunk_id, malformed, nonnegative, positive, required_blob, required_int, required_text, required_timestamp};
use crate::error::CorpusKitResult;
use persistence_kit::StorageRow;
use substrate_types::HLC;

/// Validate metadata and the existing lossless HLC wire frame, never canonical content.
pub(crate) fn validate_work_row(row: &StorageRow) -> CorpusKitResult<()> {
    canonical_chunk_id(row)?;
    if required_text(row, "source_id")?.is_empty() {
        return Err(malformed("empty work source identity"));
    }
    HLC::from_wire_bytes(required_blob(row, "stamp")?).map_err(|e| malformed(e.to_string()))?;
    required_timestamp(row, "original_write_instant")?;
    positive(required_int(row, "admission_epoch")?)?;
    let admission_sequence = positive(required_int(row, "admission_sequence")?)?;
    bitmap(row, "requirements_bitmap")?;
    let keyword_epoch = nonnegative(required_int(row, "keyword_epoch")?)?;
    let keyword_sequence = nonnegative(required_int(row, "keyword_admission_sequence")?)?;
    if (keyword_epoch == 0) != (keyword_sequence == 0) || keyword_sequence > admission_sequence {
        return Err(malformed("invalid keyword payment sequence"));
    }
    if !matches!(bitmap(row, "lifecycle_bitmap")?, 1 | 2) {
        return Err(malformed("work lifecycle must have exactly one bit"));
    }
    Ok(())
}
