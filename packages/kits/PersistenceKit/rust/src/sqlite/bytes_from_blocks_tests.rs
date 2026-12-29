// codechi:test zut
use super::bytes_from_blocks;

#[test]
fn bytes_from_blocks_rows() {
    let rows = [
        ("zero blocks", 0, 4096, 0),
        ("ordinary size", 1000, 4096, 4_096_000),
        ("block count exceeds i64", u64::MAX, 1, i64::MAX),
        ("block size exceeds i64", 1, u64::MAX, i64::MAX),
        ("product exceeds i64", 1 << 40, 1 << 30, i64::MAX),
        ("maximum i64", 9_223_372_036_854_775_807, 1, i64::MAX),
        ("zero block size", 1 << 20, 0, 0),
    ];
    for (name, blocks, block_size, expected) in rows {
        assert_eq!(bytes_from_blocks(blocks, block_size), expected, "{name}");
    }
}
