/// Accepted verbs for `append_dream_cycle_marker`: `dreamStart` and
/// `dreamEnd`. Byte-identical to the raw values of the Swift `DreamCyclePhase`
/// enum, so both ports write the same strings. The GLK → LocusKit seam
/// (`coordinator.rs`) passes a bare `&str` rather than an enum, so this
/// constant plus `validate` is what restricts the set.
pub const DREAM_CYCLE: [&str; 2] = ["dreamStart", "dreamEnd"];
