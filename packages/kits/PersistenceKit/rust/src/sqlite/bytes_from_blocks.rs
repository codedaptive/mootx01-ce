pub(crate) fn bytes_from_blocks(blocks: u64, block_size: u64) -> i64 {
    i64::try_from(blocks)
        .unwrap_or(i64::MAX)
        .saturating_mul(i64::try_from(block_size).unwrap_or(i64::MAX))
}

#[cfg(test)]
#[path = "bytes_from_blocks_tests.rs"]
mod tests;
