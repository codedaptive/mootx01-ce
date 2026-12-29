// brain/duty_claim_lease/duty_claim_leases.rs — the claim leases kept for
// jobs claimed through `claim_duty_jobs`.

use std::collections::HashMap;
use std::sync::Arc;

use crate::EstateHandle;

/// Claim leases kept for jobs claimed through `claim_duty_jobs`, per estate and
/// job id. The jobs of one claim share one lease, released when the last of
/// them is completed.
pub(crate) type DutyClaimLeases =
    std::cell::RefCell<HashMap<EstateHandle, HashMap<String, Arc<queuekit::QueueCheckpointLease>>>>;
