use super::V2HookPhase;

/// A record of a hook error that was contained by the chain.
///
/// The chain contains Rust `Err` returns.  It does not contain panics, which
/// are uncatchable at this level in normal (non-unwinding) Rust and propagate
/// normally.
pub struct V2HookFailure {
    /// The concern whose hook returned `Err`.
    pub concern_name: String,
    /// Which chain the error occurred in.
    pub phase: V2HookPhase,
    /// Human-readable description of the error, captured at containment time.
    pub error_description: String,
}
