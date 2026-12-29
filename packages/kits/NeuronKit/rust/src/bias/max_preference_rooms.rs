// bias/max_preference_rooms.rs
//
// The `MAX_PREFERENCE_ROOMS` constant.

/// Maximum number of preference records (rooms) the dense Bradley-Terry
/// fitter will accept. Each record becomes a competitor; the fitter
/// allocates O(n²) matrices and runs O(n²) sweeps, so an unbounded room
/// count is a CPU/memory-exhaustion vector (rooms are attacker-creatable
/// via capture). 200 is far above any legitimate estate's distinct-room
/// cardinality while keeping the dense fit bounded (200² × 10⁴ sweeps).
pub const MAX_PREFERENCE_ROOMS: usize = 200;
