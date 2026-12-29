use super::*;

/// The evaluator's admitted rows plus the count excluded only by the
/// default-injected sensitivity ceiling.
#[derive(Debug, Clone)]
pub struct BitmapEvaluationResult {
    pub rows: Vec<Drawer>,
    pub withheld_by_sensitivity: usize,
}
