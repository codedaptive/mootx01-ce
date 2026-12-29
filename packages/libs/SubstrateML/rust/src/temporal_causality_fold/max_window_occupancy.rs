// temporal_causality_fold/max_window_occupancy.rs
//
// `MAX_WINDOW_OCCUPANCY`: Occupancy cap for the pairing buffer (cookbook §6.4, occupancy-cap
// amendment).

/// Occupancy cap for the pairing buffer (cookbook §6.4, occupancy-cap
/// amendment). A new entry pairs against at most the `MAX_WINDOW_OCCUPANCY`
/// most-recent in-window sources; older in-window entries are dropped as
/// sources. This bounds the fold to O(entries × MAX_WINDOW_OCCUPANCY),
/// converting the otherwise-quadratic cost on a degenerate window (e.g. a
/// bulk historical import where tens of thousands of events fall inside one
/// 256-minute window) into a linear pass. The dropped sources are the oldest
/// in the window — the weakest temporal proximity — so the near-lag causal
/// signal the T matrix exists to capture is preserved. Bit-identical conformance
/// requires the same cap on every implementation.
pub const MAX_WINDOW_OCCUPANCY: usize = 512;
