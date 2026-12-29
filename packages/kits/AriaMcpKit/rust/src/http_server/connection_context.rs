//! [`ConnectionContext`]: what the accept loop hands each connection worker.

use std::sync::{Arc, Mutex};

use crate::dispatcher::Dispatcher;
use observer_sink::StatsStore;
use serving_lib::ConcurrencyGate;

/// What every connection worker shares with the accept loop.
#[derive(Clone)]
pub(super) struct ConnectionContext {
    pub(super) gate: Arc<ConcurrencyGate>,
    pub(super) sse_gate: Arc<ConcurrencyGate>,
    pub(super) dispatcher: Arc<Dispatcher>,
    /// Serializes this lane's dispatches: a worker holds it for its `route`
    /// call, exactly one at a time (`spawn_http_dispatcher` says who takes it).
    pub(super) dispatch_gate: Arc<Mutex<()>>,
    pub(super) stats_store: Option<Arc<StatsStore>>,
    pub(super) max_body_bytes: usize,
}
