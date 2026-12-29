use super::tiny_unit_static::TINY_UNIT;

/// The unit the Tiny prefers now.
pub fn tiny_unit()->fact_extraction_kit::FactComputeUnit {
    *TINY_UNIT.lock().unwrap_or_else(|poisoned|poisoned.into_inner())
}
