use super::{Lane, ModelComputeUnit};

/// One lane per chip, each with one running and one waiting slot, run in
/// arrival order by one thread, so different chips work at once and a chip
/// never idles between two requests. Work past the two slots is refused, never
/// queued: the caller paces itself on `free` (pull pacing).
pub struct ChipLanes {
    pub(super) lanes: Vec<(ModelComputeUnit, Lane)>,
}
