//! `EstateHost`, the type; named `host.rs`, not `estate_host.rs`, so the folder
//! module does not repeat its own name (clippy `module_inception`).

use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use neuron_kit::autonomic_governor::{GovernorStop, GovernorThread};

use super::host_state::HostState;
use super::worker_body::WorkerBody;
use super::{EstateDutyState, EstateHostConfig, EstateHostStopReport};
use crate::estate_registry::OpenEstate;

/// Everything one estate runs besides answering calls. See the `estate_host` module docs.
pub struct EstateHost {
    pub(super) estate: OpenEstate,
    pub(super) config: EstateHostConfig,
    pub(super) state: HostState,
    /// The duty state the admin listing reads. Written at each transition and shared
    /// with every `EstateHostStatus` the host hands out.
    pub(super) duty: Arc<Mutex<EstateDutyState>>,
    /// The one stop signal shared by the governor and every worker. Replaced
    /// at start by the governor's own signal, so latching it stops the
    /// governor loop and wakes every worker's sleep together.
    pub(super) halt: GovernorStop,
    pub(super) governor: Option<GovernorThread>,
    pub(super) workers: Vec<JoinHandle<()>>,
    pub(super) matrix: Option<JoinHandle<()>>,
    pub(super) live: Arc<AtomicUsize>,
    pub(super) marker_written: bool,
    pub(super) recall_scorer_activated: bool,
    /// Extra worker bodies added before start (the test seam).
    pub(super) pending_test_workers: Vec<WorkerBody>,
    #[cfg(feature = "test-seams")]
    pub(super) launch_probe: Option<Arc<dyn Fn(&super::launch_step::LaunchStep) + Send + Sync>>,
    #[cfg(feature = "test-seams")]
    pub(super) line_sink: Option<Arc<dyn Fn(&str) + Send + Sync>>,
    pub(super) report: Option<EstateHostStopReport>,
}
