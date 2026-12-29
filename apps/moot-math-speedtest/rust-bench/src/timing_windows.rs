// stress-test's and topk-bench's warmup and measure windows, full and --quick.
// The four values are one table read together, so they share one file, the
// one-file exception the work order allowed: one table file in place of one
// item per file. ml-bench keeps its own table: its
// quick windows are 5 ms and 20 ms.

use std::time::Duration;

/// Warmup window per measured cell in a full run.
pub const WARMUP_FULL: Duration = Duration::from_millis(50);

/// Measure window per measured cell in a full run.
pub const MEASURE_FULL: Duration = Duration::from_millis(200);

/// Warmup window per measured cell in a `--quick` run.
pub const WARMUP_QUICK: Duration = Duration::from_millis(10);

/// Measure window per measured cell in a `--quick` run.
pub const MEASURE_QUICK: Duration = Duration::from_millis(40);

#[cfg(test)]
mod tests;
