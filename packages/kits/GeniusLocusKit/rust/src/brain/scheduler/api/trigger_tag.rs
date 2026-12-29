// brain/scheduler/api/trigger_tag.rs — the stable string of a trigger family.

use super::SignalTrigger;

/// Stable string for the trigger family. Surfaced in `SignalReport.trigger_tag`
/// so reports stay debug-printable without leaking the closure-bearing
/// trigger value.
pub fn trigger_tag(t: &SignalTrigger) -> &'static str {
    match t {
        SignalTrigger::Event { .. } => "event",
        SignalTrigger::Interval { .. } => "interval",
        SignalTrigger::Condition(_) => "condition",
    }
}
