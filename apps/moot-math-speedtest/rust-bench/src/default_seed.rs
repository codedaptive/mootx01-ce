/// Default `--seed` of ml-bench, stress-test and topk-bench, used when a run
/// passes no `--seed`: the CLI default MOOT_MATH_SPEEDTEST_INTERFACE.md and
/// METHODOLOGY.md document.
pub const DEFAULT_SEED: u64 = 0xCAFEBABEDEADBEEF;

#[cfg(test)]
mod tests;
