// CHAIN_WALK_CEILING: the ceiling on the ids one chain walk returns.

/// Ceiling on the ids one chain walk returns: a DENIAL-OF-SERVICE GUARD, not
/// a ranking knob. Equal to the recall pool's `RECALL_POOL_CEILING` (65,536),
/// as the scoped recall's tunnel cap is.
pub const CHAIN_WALK_CEILING: usize = 65_536;
