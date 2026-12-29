// brain/duty_queue/duty_queued.rs — the per-process single-occupancy guard.

use std::collections::HashSet;

use super::DutyKind;
use crate::EstateHandle;

/// The per-process single-occupancy guard, stored on the coordinator.
pub type DutyQueued = std::cell::RefCell<std::collections::HashMap<EstateHandle, HashSet<DutyKind>>>;
