// `CONFLICT_CUE_VERSION`: the lexical cue engine's rejection-renewal version.

/// Version of the lexical cue engine as a REJECTION-RENEWAL key (the
/// analogue of F15's rule version). Bump when `conflict_cue`'s classification
/// meaningfully evolves: a pair rejected under cueKind@1 files a NEW
/// instance under cueKind@2 — the new engine is new evidence. Starts at
/// 1.
pub const CONFLICT_CUE_VERSION: u32 = 1;
