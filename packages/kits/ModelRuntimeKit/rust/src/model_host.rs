//! The model host: holds every model a process runs and the load state of each
//! (MODELRUNTIMEKIT_SPEC § The model worker program). It loads models through
//! the loaders it is given (CorpusKit's encoders, the product's classifier
//! backends), so it is reusable by any product; it holds no pipe or process
//! code (`mootai` adds those).

mod model_compute_unit;
mod model_compute_unit_impl;
mod model_placement;
mod display_for_model_placement;
mod model_placements;
mod model_placements_impl;
mod model_placements_capture;
mod rung_reason;
mod model_compiled_entry;
mod rung_failure;
mod walk_failure;
mod walk_rule;
mod walk_on_ladder;
mod walk_pinned;
mod note_missing_below;
mod walk_under_rule;
mod runtime_failure_for_walk;
mod host_error_for_walk;
mod hosted_placement;
mod hosted_text_kind;
mod hosted_span_encoder;
mod hosted_pair_scorer;
mod model_load_state;
mod model_load_status;
mod gpu_first_hint;
mod model_load_status_impl;
mod model_load_status_move_up;
mod chip_slot_count;
mod model_host_error;
mod display_for_model_host_error;
mod error_for_model_host_error;
mod span_encoder_loader;
mod pair_scorer_loader;
mod backend_loader;
mod backend_registration;
mod runtime_failure_for_host_error;
mod select_backend_loader;
mod load_registered_backend;
mod mootai_operation;
mod model_host_loaders;
mod model_host_loaders_impl;
mod slots_per_chip;
mod job;
mod chip_lanes;
mod lane;
mod default_for_chip_lanes;
mod chip_lanes_impl;
mod flight;
mod host_state;
mod host_state_impl;
mod host_state_landed;
mod model_host_impl;
mod refused_backend_load;
mod model_host_is_dead;
mod recheck_after_compile;
mod drop_for_model_host;
mod failure_status;
mod settled;
mod kept;
mod placement_status;
mod leader;
mod leader_impl;
mod drop_for_leader;
mod join_flight;
mod join_flight_until;
mod publish_flight;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod placement_tests;
#[cfg(test)]
mod recheck_after_compile_tests;
#[cfg(test)]
mod walk_test_support;
#[cfg(test)]
mod walk_on_ladder_tests;
#[cfg(test)]
mod walk_pinned_tests;
#[cfg(test)]
mod runtime_failure_for_walk_tests;
#[cfg(test)]
mod host_error_for_walk_tests;
#[cfg(test)]
mod load_backend_identity_tests;
#[cfg(test)]
mod load_registered_backend_tests;

pub use model_compute_unit::*;
pub use model_placement::*;
pub use model_placements::*;
pub use rung_reason::*;
pub use model_compiled_entry::*;
pub use rung_failure::*;
pub use walk_failure::*;
pub use walk_under_rule::*;
pub use runtime_failure_for_walk::*;
pub use host_error_for_walk::*;
use walk_rule::WalkRule;
use walk_on_ladder::walk_on_ladder;
use walk_pinned::walk_pinned;
use note_missing_below::note_missing_below;
pub use hosted_placement::*;
pub use hosted_text_kind::*;
pub use hosted_span_encoder::*;
pub use hosted_pair_scorer::*;
pub use model_load_state::*;
pub use model_load_status::*;
pub use chip_slot_count::*;
pub use model_host_error::*;
pub use span_encoder_loader::*;
pub use pair_scorer_loader::*;
pub use backend_loader::*;
pub use backend_registration::*;
pub use load_registered_backend::*;
pub(crate) use runtime_failure_for_host_error::runtime_failure_for_host_error;
pub use mootai_operation::*;
pub use model_host_loaders::*;
pub use slots_per_chip::*;
pub use chip_lanes::*;
use std::sync::{Arc, Mutex};
use crate::compile_ahead::CompileAheadQueue;
use flight::{Flight, Flights};
use gpu_first_hint::GPU_FIRST_HINT;
use job::Job;
use lane::Lane;
use host_state::HostState;
use failure_status::failure_status;
use settled::Settled;
use kept::kept;
use placement_status::placement_status;
use leader::Leader;
use join_flight::join_flight;
use join_flight_until::join_flight_until;
use publish_flight::publish_flight;
#[cfg(test)]
use std::collections::BTreeMap;
#[cfg(test)]
use std::sync::atomic::{AtomicUsize, Ordering};
#[cfg(test)]
use crate::{ModelPackageDescriptor, ModelRuntimeBackend};
#[cfg(test)]
use crate::process_policy;

/// The model host. A caller runs a model's requests on the lane of
/// `unit_for`; a model is in the host before its placement is recorded, so a
/// loaded model is not loaded again. Loads run outside the
/// host's lock, so other chips keep working; a backend is lent under its own
/// lock, so requests for it never overlap.
pub struct ModelHost {
    /// The per-chip lanes requests run on.
    pub lanes: ChipLanes,
    loaders: ModelHostLoaders,
    state: Arc<Mutex<HostState>>,
    registrations: Mutex<Vec<(Arc<CompileAheadQueue>, u64)>>,
}
