use super::{bitmap, canonical_chunk_id, malformed, nonnegative, positive, required_int, required_text, COUNTS_BIT};
use crate::error::CorpusKitResult;
use persistence_kit::{StorageRow, TypedValue};

/// Validate per-model accounting evidence while retaining paid or derived older admissions.
pub(crate) fn validate_model_work_row(row: &StorageRow) -> CorpusKitResult<()> {
    canonical_chunk_id(row)?;
    if required_text(row, "model_id")?.is_empty() || required_text(row, "model_version")?.is_empty() {
        return Err(malformed("empty model identity"));
    }
    positive(required_int(row, "accounting_epoch")?)?;
    let admission = positive(required_int(row, "admission_sequence")?)?;
    let requirements = bitmap(row, "requirements_bitmap")?;
    let representations = bitmap(row, "representation_bitmap")?;
    let derived = bitmap(row, "derived_bitmap")?;
    let derived_sequence = nonnegative(required_int(row, "derived_admission_sequence")?)?;
    if representations == 0 || derived & !representations != 0
        || (derived == 0) != (derived_sequence == 0) || derived_sequence > admission
    {
        return Err(malformed("invalid representation or derived evidence"));
    }
    let payment = bitmap(row, "payment_bitmap")?;
    let paid_sequence = nonnegative(required_int(row, "paid_admission_sequence")?)?;
    let payment_revision = nonnegative(required_int(row, "payment_revision")?)?;
    if payment & !requirements != 0 || paid_sequence > admission
        || (payment & COUNTS_BIT == 0) != (paid_sequence == 0)
        || (payment & COUNTS_BIT == 0) != (payment_revision == 0)
    {
        return Err(malformed("invalid counts payment evidence"));
    }
    let generation = nonnegative(required_int(row, "basis_generation")?)?;
    match (generation, row.get("basis_digest")) {
        (0, Some(TypedValue::Null)) => (),
        (1.., Some(TypedValue::Text(digest))) if !digest.is_empty() => (),
        _ => return Err(malformed("basis generation and digest disagree")),
    }
    match row.get("codec_identity") {
        Some(TypedValue::Null) if requirements & COUNTS_BIT == 0 => (),
        Some(TypedValue::Blob(codec)) if requirements & COUNTS_BIT == 0 || !codec.is_empty() => (),
        _ => return Err(malformed("invalid or absent counts codec identity")),
    }
    Ok(())
}
