use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex};

use neuron_kit::autonomic_governor::GovernorStop;

use super::host_state::HostState;
use super::{EstateDutyState, EstateHost, EstateHostConfig};
use crate::estate_registry::OpenEstate;

impl EstateHost {
    pub fn new(estate: OpenEstate, config: EstateHostConfig) -> Self {
        Self {
            estate,
            config,
            state: HostState::NotStarted,
            duty: Arc::new(Mutex::new(EstateDutyState::NotStarted)),
            halt: GovernorStop::new(),
            governor: None,
            workers: Vec::new(),
            matrix: None,
            live: Arc::new(AtomicUsize::new(0)),
            marker_written: false,
            recall_scorer_activated: false,
            pending_test_workers: Vec::new(),
            #[cfg(feature = "test-seams")]
            launch_probe: None,
            #[cfg(feature = "test-seams")]
            line_sink: None,
            report: None,
        }
    }
}
