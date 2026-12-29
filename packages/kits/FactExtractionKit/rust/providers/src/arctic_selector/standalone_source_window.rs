use fact_extraction_kit::FactExtractionError;

pub(crate) fn check_standalone_source_window(id_count: usize) -> Result<(), FactExtractionError> {
    if id_count > 512 {
        return Err(FactExtractionError::InvalidRequest("selector source exceeds 512 tokens".into()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "standalone_source_window_tests.rs"]
mod tests;
