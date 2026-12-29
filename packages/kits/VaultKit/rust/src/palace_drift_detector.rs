//! palace_drift_detector — diffs the live MemPalace tool surface against the
//! pump's expected manifest.
//!
//! At pump start the orchestrator calls `tools/list` and diffs the live
//! surface against the tools+args the pump was written for. If a tool was
//! renamed/removed, a required arg the pump depends on disappeared, or a NEW
//! required arg appeared that the pump does not supply, the pump HALTS with a
//! precise diff rather than writing garbage. Only NAME presence and
//! REQUIRED-arg facts are asserted (added optional args are forward-compatible).

mod diff;
mod expected_manifest;
mod palace_drift_error;
mod palace_drift_finding;
mod palace_expected_tool;
mod palace_live_tool;

pub use diff::diff;
pub use expected_manifest::expected_manifest;
pub use palace_drift_error::PalaceDriftError;
pub use palace_drift_finding::PalaceDriftFinding;
pub use palace_expected_tool::PalaceExpectedTool;
pub use palace_live_tool::PalaceLiveTool;
