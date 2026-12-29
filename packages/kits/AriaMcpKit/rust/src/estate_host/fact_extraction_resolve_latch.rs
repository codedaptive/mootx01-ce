//! Gates the preference reconciler's signal 14 spec build so the "no extractor
//! is available" notice prints once per build that finds none (ARIA_MCP_SPEC
//! 8.5.3), not once per tick.
//!
//! While the fact-extraction switch is on and no signal 14 is registered,
//! `reconcile_runtime_signal` would call its spec builder every tick, and each
//! call rebuilds the fact extractor through `build_fact_extraction_cycle`,
//! which prints the notice when it finds none. The latch is set when the
//! rebuild returns `None`, and while it is set the rebuild is skipped and no
//! spec is offered. An off tick or a registered signal clears it, so the next
//! entry into the unregistered state rebuilds.
//!
//! The latch starts set when the host start already built with the switch on,
//! found no cycle and registered nothing: that build already printed why, when
//! it could (the notice, a preferred-worker rejection line, or nothing when the
//! coordinator lock or a preference read failed).
//!
//! Trade-off: while the switch stays on and nothing is registered, the
//! extractor is not rebuilt, so an extractor staged after the last build is
//! picked up at the next off-to-on flip or at the next host start.
//!
//! Twin: Swift `FactExtractionResolveLatch` (Sources/AriaResident).

pub struct FactExtractionResolveLatch {
    pub(super) latched: bool,
}
