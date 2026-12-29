// substrate_lib_telemetry.rs
//
// Self-report telemetry emission helpers for substrate-lib.
//
// ## Off-path guarantee
//
// Every emit is wrapped in the `report!` macro, which expands to
// `if Intellectus::is_enabled() { report_sample(make()) }`. When
// monitoring is disabled (the default), the macro body is never
// entered and the `StatSample` struct is never constructed. Off-path
// cost: one `AtomicBool::load(Acquire)` + branch. No allocation,
// no lock acquisition.
//
// ## Determinism
//
// Timestamps are caller-supplied (`ts` parameter as `f64` epoch seconds).
// No clock is ever read inside this module. The caller stamps once at
// the verb boundary; the helpers pass the value straight to the sample.
//
// ## Metric names
//
// Names and tag keys must match the `metric` module constants (substrate_lib_telemetry/metric.rs). "(wired)" means a
// production path calls the emit helper; "helper defined" means no production path does.
//
//   substratelib.verb.capture_count       — per successful Substrate::capture (wired)
//   substratelib.verb.mutate_count        — per successful Substrate::mutate (wired)
//   substratelib.verb.withdraw_count      — per successful Substrate::withdraw (wired)
//   substratelib.verb.expunge_count       — per successful Substrate::expunge (wired)
//   substratelib.verb.recall_count        — per Substrate::recall call (wired)
//   substratelib.verb.reanchor_count      — per successful Substrate::reanchor (wired)
//   substratelib.audit_gate.admit_count   — helper defined; no production caller
//   substratelib.audit_gate.reject_count  — helper defined; no production caller
//   substratelib.write_gate.admitted_count — helper defined; no production caller
//   substratelib.write_gate.rejected_count — helper defined; no production caller

// ─────────────────────────────────────────────────────────────────
// Metric name constants
// ─────────────────────────────────────────────────────────────────

/// Metric names for the `substratelib.*` namespace.
///
/// All emission points reference these constants so the catalogue is
/// discoverable in one place.
pub mod metric;

// ─────────────────────────────────────────────────────────────────
// Emit helpers: AuditGate
// ─────────────────────────────────────────────────────────────────

mod emit_audit_gate_admit;
pub use emit_audit_gate_admit::emit_audit_gate_admit;
mod emit_audit_gate_reject;
pub use emit_audit_gate_reject::emit_audit_gate_reject;

// ─────────────────────────────────────────────────────────────────
// Emit helpers: Write-gate decisions
// ─────────────────────────────────────────────────────────────────

mod emit_write_gate_admitted;
pub use emit_write_gate_admitted::emit_write_gate_admitted;
mod emit_write_gate_rejected;
pub use emit_write_gate_rejected::emit_write_gate_rejected;

// ─────────────────────────────────────────────────────────────────
// Emit helpers: Verb activity
// ─────────────────────────────────────────────────────────────────

mod emit_verb_capture_count;
pub use emit_verb_capture_count::emit_verb_capture_count;
mod emit_verb_mutate_count;
pub use emit_verb_mutate_count::emit_verb_mutate_count;
mod emit_verb_withdraw_count;
pub use emit_verb_withdraw_count::emit_verb_withdraw_count;
mod emit_verb_expunge_count;
pub use emit_verb_expunge_count::emit_verb_expunge_count;
mod emit_verb_recall_count;
pub use emit_verb_recall_count::emit_verb_recall_count;
mod emit_verb_reanchor_count;
pub use emit_verb_reanchor_count::emit_verb_reanchor_count;
