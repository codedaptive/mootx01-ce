use std::sync::Arc;

use super::{extraction_cycle, CycleClock, TypedFactExtractionCycle};

/// Prepare the signal-14 cycle for an already-built fact extractor.
/// Each invocation re-reads the live estate preference: Off returns zero without
/// activation; On activates the selected extractor and runs a bounded batch.
/// Deferring activation keeps the build itself from activating anything and
/// prevents an Off tick from changing extraction state.
///
/// The cycle it returns is the non-settle cycle on the wall clock.
///
/// Production reaches the same decision and activation path through
/// `configured_extraction_cycle`, which builds the extractor client (the native
/// package or the Tiny) and then calls `extraction_cycle`. Tests call this
/// function directly with a stub `FactExtractor` so the path can be driven
/// without real model assets on disk.
///
/// The resident never calls this function directly; it goes through
/// `build_fact_extraction_cycle`.
///
/// A test that deletes the `Some` return in this function, removes the
/// `activate_fact_extractor` call, or breaks the cycle closure goes red on the
/// On-path gate in `fact_extraction_cycle_tests.rs`.
pub fn activate_and_build_extraction_cycle(
    extractor: Arc<dyn fact_extraction_kit::contract::FactExtractor>,
    coord: &Arc<std::sync::Mutex<genius_locus_kit::EstateCoordinator>>,
    handle: genius_locus_kit::EstateHandle,
) -> Option<TypedFactExtractionCycle> {
    extraction_cycle(extractor, coord, handle, false, CycleClock::wall())
}
