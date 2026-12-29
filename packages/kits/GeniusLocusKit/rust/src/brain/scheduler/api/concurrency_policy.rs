// brain/scheduler/api/concurrency_policy.rs — the per-signal concurrency policy.

/// Concurrency policy from architecture spec §7.8.5. The serial-lane
/// decision means the Rust scheduler treats both variants as
/// single-instance — recorded in `SignalReport.concurrency_policy`
/// so the diagnostic surfaces the request and the enforcement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConcurrencyPolicy {
    Single,
    Bounded { max_instances: u32 },
}
