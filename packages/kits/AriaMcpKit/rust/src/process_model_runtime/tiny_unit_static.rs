//! `TINY_UNIT`, in its own file because `set_tiny_unit` sets it and
//! `tiny_unit` reads it, and a static has one definition.

/// The Tiny extractor's preferred compute unit for this process
/// (`fact_extraction.extractor_unit`): the resident sets it from the served
/// estate's row (`set_tiny_unit`) before the Tiny loads, and the process
/// factory reads it at each load. Process-wide because the manager and its
/// models are. The GPU until set.
pub(super) static TINY_UNIT:std::sync::Mutex<fact_extraction_kit::FactComputeUnit>=std::sync::Mutex::new(fact_extraction_kit::FactComputeUnit::Gpu);
