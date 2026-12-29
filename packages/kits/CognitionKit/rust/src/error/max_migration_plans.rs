//! The cap on migration plans that `run_migration_benchmark` accepts.

/// DoS bounds on attacker-influenceable migration input.
pub const MAX_MIGRATION_PLANS: usize = 20;
