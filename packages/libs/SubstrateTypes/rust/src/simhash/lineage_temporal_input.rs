/// Block 2 input (cookbook § 3.4): 64 bits assembled as
///   bits 0..16   lineage_id FNV-1a (16 bits)
///   bits 16..24  capture-week bucket (8 bits)
///   bits 24..32  defer-pattern hash (8 bits)
///   bits 32..40  completion bucket (8 bits)
///   bits 40..64  behavioral-recency vector (24 bits)
pub fn lineage_temporal_input(
    lineage_hash: u16,
    capture_week_bucket: u8,
    defer_pattern_hash: u8,
    completion_bucket: u8,
    behavioral_recency: u32,
) -> Vec<u64> {
    let mut w: u64 = 0;
    w |= lineage_hash as u64;
    w |= (capture_week_bucket as u64) << 16;
    w |= (defer_pattern_hash as u64) << 24;
    w |= (completion_bucket as u64) << 32;
    w |= ((behavioral_recency as u64) & 0xFF_FFFF) << 40;
    vec![w]
}
