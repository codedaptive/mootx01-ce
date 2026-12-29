use std::collections::HashSet;

use super::{IngressHook, PreDecodeHook, V2EgressHook};

/// The ARIA v2 pre/post processor.
///
/// Build-once and immutable.  Validated at construction, then `Send + Sync`.
/// The three hook chains (transform, ingress, egress) run in ascending
/// declared-position order; textual registration order has no effect.
///
/// **Transform** runs before argument decode, so a hook can remove a key the
/// strict decoder rejects or add one before it runs.  In production four
/// concerns register on this phase (`mode`, `report_withheld`,
/// `chest_diversity`, `event_window`, at positions 1 to 4) through
/// `chain_registry::aria_v2_pre_decode_registrations`.
///
/// **Ingress (record)** runs after the frozen guard and after decode.  Counting
/// runs here because a refused call is not a call and a decode-failed call is
/// not a call.  A hook receives the tool name and the arguments, may mutate
/// them, and may record state for delivery to its own egress hook only.
///
/// **Egress** runs after the handler returns.  A hook receives the tool name,
/// the current result, and any state its own ingress hook recorded.
///
/// **Throw policy** (all five rules, no hook error escapes the chain):
/// 1. An egress transform hook that returns `Err`: result unchanged, chain
///    continues, failure recorded.
/// 2. A gate hook that returns `Err`: chain halts fail-closed.  A guard that
///    cannot decide must not be assumed to permit.
/// 3. An ingress hook that returns `Err`: arguments unchanged, no state
///    recorded, that concern's egress hook does not run.
/// 4. If the failed-ingress concern has a gate egress hook: chain halts
///    fail-closed at that egress position (rule 2 applied retroactively).
/// 5. A pre-decode transform hook that returns `Err`: arguments unchanged,
///    chain continues, failure recorded.
///
/// **Scope of containment:** Rust `Err` returns are contained.  Panics are not
/// catchable by this component in normal (non-unwinding) Rust and propagate
/// normally.
///
/// This component does **not** synthesize a refusal payload on a halt.  It
/// halts, returns the payload unmodified, and tells the caller why.  The caller
/// renders.  This keeps the component free of the envelope types, which differ
/// between ports.
pub struct V2CallChain {
    /// Pre-decode transform hooks sorted by declared position (ascending).
    pub(super) transform_chain: Vec<(String, PreDecodeHook)>,
    /// Ingress (record) hooks sorted by declared position (ascending).
    pub(super) ingress_chain: Vec<(String, IngressHook)>,
    /// Egress hooks sorted by declared position (ascending).
    pub(super) egress_chain: Vec<(String, V2EgressHook)>,
    /// Names of concerns whose egress hook is a gate (for fail-closed lookup).
    pub(super) gating_concerns: HashSet<String>,
}
