//! `VEC_MAGIC`: the `.vec` sidecar's magic bytes.

/// On-disk magic bytes. "VEC1" in ASCII.
pub const VEC_MAGIC: [u8; 4] = [0x56, 0x45, 0x43, 0x31];
