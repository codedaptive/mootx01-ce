// LEXICAL_DEPTH: the depth of the internal lexical call.

/// Depth of the internal lexical call (sheet §8): the BM25 list the head is cut
/// from and the fusion reorders. Production depth: a coordinator's
/// `lexical_depth` starts here and only a test lowers it. It is deliberately
/// NOT the request's `frontier_k` (clamped to [64, 256]): the clamp bounds the
/// pool that enters the weighted score, not the lexical order the rerank reads.
pub const LEXICAL_DEPTH: usize = 1000;
