// estate_clock.rs: the module index of the storage-instance clocks.
//! Storage-instance clocks. Clock locks are leaf locks and acquire nothing while held.
//! A caller may hold its own queue-state lock; chunk and queue locks are never held together.
//! The registry lock creates no strong Storage reference, so no Storage drops under it, and
//! chunk stamping returns errors rather than panicking under the chunk lock.

mod chunk_clock;
mod chunk_seeding;
mod estate_clocks;
mod select_chunk_seed;
mod send_packed_hlc;
mod stamps;

use chunk_clock::ChunkClock;
pub(crate) use estate_clocks::EstateClocks;
pub(crate) use select_chunk_seed::select_chunk_seed;
pub(crate) use send_packed_hlc::send_packed_hlc;

// The names the test modules below reach through `use super::*`.
#[cfg(test)]
use crate::error::CorpusKitError;
#[cfg(test)]
use std::sync::Mutex;
#[cfg(test)]
use substrate_types::hlc::{HLCGenerator, HLC};

#[cfg(test)]
#[path = "estate_clock_refusal_tests.rs"]
mod refusal_tests;

/// The tests' clock and probe builders and the shared clock-vector decoder. Lives in `estate_clock/test_support.rs`.
#[cfg(test)]
mod test_support;
/// The shared clock-vector tests. Lives in `estate_clock/clock_vector_tests.rs`.
#[cfg(test)]
mod clock_vector_tests;
/// The chunk and queue stamp tests. Lives in `estate_clock/stamp_tests.rs`.
#[cfg(test)]
mod stamp_tests;
/// The chunk-clock raise tests. Lives in `estate_clock/raise_tests.rs`.
#[cfg(test)]
mod raise_tests;
