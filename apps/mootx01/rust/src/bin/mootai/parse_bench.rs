//! `parse_bench`: the `mootai bench` arguments on this platform.

use super::bench_options::BenchOptions;
use super::parse_bench_on::parse_bench_on;

pub(super) fn parse_bench(arguments: Vec<String>) -> Result<BenchOptions, String> {
    parse_bench_on(arguments, cfg!(windows))
}

#[cfg(test)]
#[path = "parse_bench_tests.rs"]
mod tests;
