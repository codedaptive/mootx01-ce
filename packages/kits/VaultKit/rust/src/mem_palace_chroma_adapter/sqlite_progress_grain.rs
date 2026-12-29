/// SQLite virtual-machine steps between progress-handler callbacks.
///
/// 1,000,000, which at the full step budget fires the handler about a
/// thousand times — frequent enough to abandon a pathological query
/// promptly, rare enough that the callback itself costs nothing
/// measurable.
pub const SQLITE_PROGRESS_GRAIN: usize = 1_000_000;
