/// The most reruns `admit_with_rerun` runs. A read whose audits keep failing
/// stops here and serves the last result with every unaudited restricted or
/// secret drawer removed.
pub const MAXIMUM_RERUNS: usize = 3;
