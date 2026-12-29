use super::*;

pub(super) fn undecodable_verdict(
    skipped: usize,
    first: Option<Result<Drawer, LocusKitError>>,
) -> Result<Option<bool>, LocusKitError> {
    if skipped > 0 {
        return Ok(Some(true));
    }
    match first {
        None => Ok(None),
        Some(Ok(_)) => Ok(Some(false)),
        Some(Err(LocusKitError::CorruptStoredValue { .. })) => Ok(Some(true)),
        Some(Err(error)) => Err(error),
    }
}
