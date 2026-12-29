use super::BenchPlan;

impl BenchPlan {
    /// `repeats` passes, no minimum duration.
    pub fn repeats(repeats: usize) -> Self { Self { repeats, minimum_seconds: 0.0 } }
}
