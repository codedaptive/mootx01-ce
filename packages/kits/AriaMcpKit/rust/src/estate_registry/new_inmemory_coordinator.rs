//! `new_inmemory_coordinator`: the coordinator an in-memory registry opens its
//! default estate in.

use genius_locus_kit::EstateCoordinator;

use super::{EstateOpening, EstateRegistry};

/// A new coordinator for an in-memory registry: the registry's base
/// coordinator, with the process's runtime-accounting context and the encoder
/// compute units `opening` asks for. Set before the coordinator is shared, so
/// no lock is taken.
pub(super) fn new_inmemory_coordinator(opening: &EstateOpening) -> EstateCoordinator {
    let mut coordinator = EstateRegistry::coordinator();
    coordinator.set_runtime_accounting_context(Some(crate::runtime_accounting::context()));
    coordinator.set_encoder_compute_units(opening.encoder_compute_units);
    coordinator
}
