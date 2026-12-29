// ml-bench's warmup and measure windows, full and --quick. The four values
// are one table read together, so they share one file.

use std::time::Duration;

pub(crate) const WARMUP_FULL: Duration = Duration::from_millis(50);
pub(crate) const MEASURE_FULL: Duration = Duration::from_millis(200);
pub(crate) const WARMUP_QUICK: Duration = Duration::from_millis(5);
pub(crate) const MEASURE_QUICK: Duration = Duration::from_millis(20);
