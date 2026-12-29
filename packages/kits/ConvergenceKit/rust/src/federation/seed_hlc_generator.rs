//! Test support for the Federation backend, compiled only with the
//! `test-support` feature. Not production API.

use std::sync::PoisonError;

use substrate_types::hlc::HLCGenerator;

use super::FederationSyncEngine;

/// Replace the engine's shared HLC generator state with `generator`.
///
/// Lets a test start the engine's clock from a chosen state, such as an
/// exhausted generator (`HLCGenerator::with_state` at the largest wall time
/// and counter), to prove how `push` behaves when the next HLC cannot be
/// minted. The engine's observer workers share this generator, so the seeded
/// state applies to them too.
pub fn seed_hlc_generator(engine: &FederationSyncEngine, generator: HLCGenerator) {
    *engine
        .state
        .hlc_generator
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = generator;
}
