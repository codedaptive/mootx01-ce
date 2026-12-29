use super::{IngressHook, PreDecodeHook, V2EgressHook};

/// One concern's contribution to the chain.
///
/// A concern may declare a transform hook, an ingress hook, an egress hook, any
/// combination, or none.  Position lives in independent spaces for each phase:
/// a transform position of 10, an ingress position of 10, and an egress
/// position of 10 are all unrelated.  Ordering within each chain is by
/// ascending position; duplicate positions within a chain are rejected at
/// [`V2CallChain::new`](super::V2CallChain::new).
pub struct V2ChainRegistration {
    pub concern_name: String,
    /// Pre-decode argument transform.  Runs before the strict argument decoder
    /// so a hook can remove a key it would otherwise reject.
    pub transform: Option<(i32, PreDecodeHook)>,
    pub ingress: Option<(i32, IngressHook)>,
    pub egress: Option<(i32, V2EgressHook)>,
}
