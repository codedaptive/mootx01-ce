//! The sidecar's partition index encoding.

use super::*;

// ── Partition index encode / decode ───────────────────────────────────────

pub(super) fn encode_partitions(partitions: &[ModelPartitionEntry], buf: &mut Vec<u8>) {
    buf.extend_from_slice(&(partitions.len() as u32).to_le_bytes());
    for p in partitions {
        let mid = p.model_id.as_bytes();
        buf.extend_from_slice(&(mid.len() as u32).to_le_bytes());
        buf.extend_from_slice(mid);
        buf.extend_from_slice(&(p.start as u32).to_le_bytes());
        buf.extend_from_slice(&(p.end as u32).to_le_bytes());
    }
}

pub(super) fn decode_partitions(
    data: &[u8],
    pos: usize,
) -> Result<(Vec<ModelPartitionEntry>, usize), SynapseKitError> {
    if pos + 4 > data.len() {
        return Ok((vec![], 0)); // absent block = no runs (valid only for an empty array)
    }
    let count = read_le_u32(data, pos)? as usize;
    let mut p = pos + 4;
    let mut partitions = Vec::with_capacity(count);
    for _ in 0..count {
        let mid = read_utf8_string(data, p)?;
        p += 4 + mid.len();
        check_bounds(data, p, 8, "partition range")?;
        let lo = read_le_u32(data, p)? as usize; p += 4;
        let hi = read_le_u32(data, p)? as usize; p += 4;
        partitions.push(ModelPartitionEntry::new(mid, lo, hi));
    }
    Ok((partitions, p - pos))
}
