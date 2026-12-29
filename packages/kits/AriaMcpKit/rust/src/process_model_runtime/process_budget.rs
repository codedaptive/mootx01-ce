use super::physical_memory_bytes;

/// Conservative 25%-of-RAM, 4 GiB maximum. No operator-set limit exists.
pub(super) fn process_budget()->i64 {
    physical_memory_bytes().map(|bytes|(bytes/4).min(4*1024*1024*1024) as i64)
        .unwrap_or(2*1024*1024*1024)
}
