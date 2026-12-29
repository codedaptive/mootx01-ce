/// Maximum SQLite virtual-machine steps before a query is abandoned.
///
/// 1,000,000,000 against a measured ~8,850,000 for the whole real palace
/// — a 113x factor, roughly 30-60 seconds of work at the measured
/// throughput. This catches what the row and byte caps cannot: a corrupt
/// or hostile database whose query plan degenerates (a missing index
/// turning the metadata join into a nested loop) and burns instructions
/// WITHOUT returning rows, so neither the row counter nor the byte
/// counter ever advances.
pub const MAX_SQLITE_VM_STEPS: usize = 1_000_000_000;
