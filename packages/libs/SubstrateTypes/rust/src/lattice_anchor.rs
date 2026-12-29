//! Lattice anchor reference per cookbook §2.7 / I-16.
//!
//! Sixteen bytes: an 8-byte UDC code plus an 8-byte Q-ID pointer
//! (or 0 for null). Pure data.

/// Lattice anchor reference per § 2.7 / I-16.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LatticeAnchor {
    /// FNV-1a 64-bit hash of the dotted UDC string (see `udc`).
    pub udc_code: u64,
    /// FNV-1a 64-bit hash of the Q-ID string; 0 is null (see `udc_qid`).
    pub qid_pointer: u64, // 0 = null
}

impl LatticeAnchor {
    /// Build an anchor from its two raw 64-bit fields. No hashing.
    pub fn new(udc_code: u64, qid_pointer: u64) -> Self {
        Self { udc_code, qid_pointer }
    }

    /// FNV-1a 64-bit hash of a string's bytes. Output is wire-stable across ports.
    pub fn fnv1a64(s: &str) -> u64 {
        crate::fnv::hash64_bytes(s.as_bytes())
    }

    /// Build an anchor from a dotted UDC string, hashing with FNV-1a
    /// 64-bit so the same string yields the same anchor.
    pub fn udc(udc_string: &str) -> Self {
        Self { udc_code: Self::fnv1a64(udc_string), qid_pointer: 0 }
    }

    /// Factory carrying BOTH the UDC class AND the varied per-content Q-ID:
    /// hashes each string with FNV-1a 64-bit. Without the Q-ID the anchor
    /// collapses to the UDC code alone (a uniform "Knowledge" class for most
    /// prose), so matrix O/T coordinates lose all per-content signal. An
    /// empty `qid_string` yields qid_pointer 0 (null), identical to `udc`.
    pub fn udc_qid(udc_string: &str, qid_string: &str) -> Self {
        Self {
            udc_code: Self::fnv1a64(udc_string),
            qid_pointer: if qid_string.is_empty() { 0 } else { Self::fnv1a64(qid_string) },
        }
    }

    /// True when both fields are zero.
    pub fn is_null(&self) -> bool {
        self.udc_code == 0 && self.qid_pointer == 0
    }
}
