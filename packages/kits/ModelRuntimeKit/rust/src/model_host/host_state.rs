use std::any::Any;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use crate::ModelRuntimeBackend;
use super::{Flights, HostedPairScorer, HostedSpanEncoder, ModelLoadStatus};
use super::host_state_landed::Landed;

#[derive(Default)]
pub(super) struct HostState {
    pub(super) encoders: HashMap<String, Arc<dyn HostedSpanEncoder>>,
    pub(super) scorers: HashMap<String, Arc<dyn HostedPairScorer>>,
    pub(super) backends: HashMap<String, Arc<Mutex<Box<dyn ModelRuntimeBackend>>>>,
    pub(super) hosted: HashMap<String, Arc<dyn Any + Send + Sync>>,
    pub(super) states: BTreeMap<String, ModelLoadStatus>,
    // One map per kind, so a joiner waits only on a load of its own kind: a span
    // encoder and a pair scorer that share a name do not wait on each other.
    pub(super) encoding: Flights<Arc<dyn HostedSpanEncoder>>,
    pub(super) scoring: Flights<Arc<dyn HostedPairScorer>>,
    pub(super) loading_backends: Flights<()>,
    pub(super) loading_hosted: Flights<Arc<dyn Any + Send + Sync>>,
    // Bumped by `unload_all_within` and `unload_backend`. Every
    // load captures it under the lock that lists its flight; the kinds other than
    // backends ignore it.
    pub(super) backend_epoch: u64,
    // The epoch each package's backend loads were last discarded at, set by
    // `unload_backend` for its package and by `unload_all_within` for every backend load
    // in flight. A load whose package carries a mark newer than the epoch it captured is
    // discarded; a load listed after the mark captured an epoch at least as new.
    pub(super) backend_discards: HashMap<String, u64>,
    pub(super) landed: HashMap<String, Landed>,
    pub(super) compile_waits: HashSet<String>,
}
