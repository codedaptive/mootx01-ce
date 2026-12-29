/// The timing a run follows: passes over the inputs after the first call,
/// and the seconds the items must run at least (so a stack sample of that
/// length sees them run).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BenchPlan {
    pub repeats: usize,
    pub minimum_seconds: f64,
}
