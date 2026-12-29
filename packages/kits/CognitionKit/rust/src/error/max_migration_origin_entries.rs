//! The cap on origin entries that `run_migration_benchmark` accepts (a DoS bound on migration input).

pub const MAX_MIGRATION_ORIGIN_ENTRIES: usize = 5000;
