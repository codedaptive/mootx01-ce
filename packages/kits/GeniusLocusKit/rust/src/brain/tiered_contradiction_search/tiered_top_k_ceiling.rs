// `TIERED_TOP_K_CEILING`: the hard ceiling on a tiered search's `top_k`.

/// Hard ceiling on `top_k` — a DoS bound, not a tuning knob. The
/// lexical lanes over-fetch at 3×top_k, so this cap bounds a single
/// search at 150 screened findings per lane no matter what the caller
/// (ultimately the MCP layer) asks for. Input validation is the MCP
/// layer's job; the engine guards anyway.
pub const TIERED_TOP_K_CEILING: usize = 50;
