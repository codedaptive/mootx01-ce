use super::{GateHook, TransformHook};

/// Two kinds of egress hook.  The enum is the only representation — there is
/// no `is_gate` boolean.
pub enum V2EgressHook {
    Transform(TransformHook),
    Gate(GateHook),
}
