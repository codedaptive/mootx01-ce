use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::stall::Stall;
use super::GateLivenessFailure;

pub struct GateLivenessMonitor {
    pub(super) bound: Duration,
    pub(super) now: Arc<dyn Fn() -> Instant + Send + Sync>,
    pub(super) report: Arc<dyn Fn(GateLivenessFailure) + Send + Sync>,
    pub(super) stall: Mutex<Option<Stall>>,
}
