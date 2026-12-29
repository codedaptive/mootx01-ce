// brain/scheduler/api/resource_cost_estimate.rs — a per-signal resource cost estimate.

/// Per-signal resource cost estimate per architecture spec §11.3.
/// Carried as metadata only — the scheduler does not budget against
/// it yet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResourceCostEstimate {
    pub cpu: f64,
    pub memory_bytes: i64,
    pub io_ops: i64,
}

impl ResourceCostEstimate {
    pub const ZERO: ResourceCostEstimate = ResourceCostEstimate {
        cpu: 0.0,
        memory_bytes: 0,
        io_ops: 0,
    };
}
