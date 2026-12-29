// `SWEEP_DEFAULT_BUCKET_CAP`: the coordinate-index bucket cap the coordinator
// seam passes to `run_sweep`.

use crate::brain::conflict_projection_pass::DEFAULT_BUCKET_CAP;

/// Default bucket cap re-export for the coordinator seam.
pub const SWEEP_DEFAULT_BUCKET_CAP: usize = DEFAULT_BUCKET_CAP;
