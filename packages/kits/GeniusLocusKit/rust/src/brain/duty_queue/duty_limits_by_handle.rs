// brain/duty_queue/duty_limits_by_handle.rs — host-supplied duty limits per
// estate.

use super::DutyLimits;
use crate::EstateHandle;

/// Host-supplied limits per estate; absent → `DutyLimits::default()`.
pub type DutyLimitsByHandle = std::cell::RefCell<std::collections::HashMap<EstateHandle, DutyLimits>>;
