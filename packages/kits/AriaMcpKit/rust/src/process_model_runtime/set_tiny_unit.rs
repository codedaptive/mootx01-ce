use super::tiny_unit_static::TINY_UNIT;

/// Set the unit every later Tiny load prefers.
pub fn set_tiny_unit(unit:fact_extraction_kit::FactComputeUnit) {
    *TINY_UNIT.lock().unwrap_or_else(|poisoned|poisoned.into_inner())=unit;
}
