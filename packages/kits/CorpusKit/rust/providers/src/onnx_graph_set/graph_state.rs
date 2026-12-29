//! `GraphState`: what a re-attempt or a fall-back can change in an `OnnxGraphSet`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use corpus_kit::encoder::ComputePlacement;
use onnx_runtime_lib::ProviderList;
use ort::session::Session;

use crate::fall_back_watch::FallBackWatch;
use crate::shape_ladder::InferenceShape;

/// What a re-attempt or a fall-back can change: where the sessions run, the
/// providers new sessions use, the sessions, when the engine was last
/// re-attempted, the generation, bumped whenever the providers and sessions
/// are replaced, and whether a fall-back is moving the set off the engine
/// (with the lookups waiting for it).
pub(super) struct GraphState {
    pub(super) placement: ComputePlacement,
    pub(super) list: Option<ProviderList>,
    pub(super) sessions: HashMap<InferenceShape, Arc<Mutex<Session>>>,
    /// On `reattempt_clock`.
    pub(super) last_reattempt: Option<std::time::Duration>,
    pub(super) generation: u64,
    pub(super) fall_back: FallBackWatch,
}

impl AsMut<FallBackWatch> for GraphState {
    fn as_mut(&mut self) -> &mut FallBackWatch {
        &mut self.fall_back
    }
}
