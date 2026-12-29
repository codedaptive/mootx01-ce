/// What one re-grade wrote: the facts whose access it re-derived, how many of
/// them were accepted facts it moved to contested, and how many facts the floor
/// held above a relaxation ([`floor_held`](super::floor_held); LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
/// Count; counted whether or not
/// the fact was written).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Outcome {
    pub regraded: usize,
    pub demoted: usize,
    pub held_up: usize,
}
