/// Estate tag that every ml-bench algorithm call carries. Telemetry stays off
/// because Intellectus is disabled by default; the tag is only a label and
/// does not switch telemetry on.
pub const BENCH_ESTATE: &str = "bench";

#[cfg(test)]
mod tests;
