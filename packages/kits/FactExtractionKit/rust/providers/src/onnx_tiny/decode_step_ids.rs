use fact_extraction_kit::FactExtractionError;

pub(super) fn decode_step_ids(token: u32, position: usize) -> Result<(i32, i32), FactExtractionError> {
    match (i32::try_from(token), i32::try_from(position)) {
        (Ok(id), Ok(slot)) => Ok((id, slot)),
        _ => Err(FactExtractionError::InferenceFailed("NuExtract decode_b input is past Int32".into())),
    }
}

#[cfg(test)]
#[path = "decode_step_ids_tests.rs"]
mod tests;
