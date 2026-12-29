// LANE_RANK_KEYS: the lane keys lane_rank may carry, in their fixed order.

/// The lane keys `lane_rank` may carry, in the fixed order every formula and
/// the log walk them; the order is load-bearing for byte-identical logs.
pub const LANE_RANK_KEYS: [&str; 7] = ["locus", "graph", "bm25", "hamming", "dense", "span", "cross"];
