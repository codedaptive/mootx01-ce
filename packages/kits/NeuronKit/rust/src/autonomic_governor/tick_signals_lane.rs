//! The `tick_signals_lane` function: one tick of the governor's standing-signals lane.

use genius_locus_kit::{SchedulerDispatcher, SerialLaneScheduler};

/// Tick the standing-signals lane at `now_nanos` and report whether it ticked.
///
/// Returns true only when a lane is present and its tick succeeds. A refused tick
/// (for example `CounterExhausted`) is logged and returns false, as does a missing lane.
pub(super) fn tick_signals_lane<D: SchedulerDispatcher>(
    scheduler: Option<&mut SerialLaneScheduler<D>>,
    now_nanos: i64,
) -> bool {
    match scheduler {
        None => false,
        Some(lane) => match lane.tick(now_nanos) {
            Ok(()) => true,
            Err(error) => {
                eprintln!("AutonomicGovernor: signals tick error: {error}");
                false
            }
        },
    }
}

#[cfg(test)]
#[path = "tick_signals_lane_tests.rs"]
mod tests;
