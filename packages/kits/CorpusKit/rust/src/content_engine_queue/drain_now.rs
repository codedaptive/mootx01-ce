// drain_now.rs: `drain_now`, the wall-clock instant a drain claim passes to the queue.

use super::*;

pub(super) fn drain_now() -> f64 {
    wall_now_secs()
}
