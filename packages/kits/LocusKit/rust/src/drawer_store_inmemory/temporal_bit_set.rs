//! Testing one bit of a 256-bit fingerprint.
use super::*;

/// Returns true when the given bit (0-based) is set in `fp`.
/// Layout: block0=bits 0–63, block1=64–127, block2=128–191, block3=192–255.
/// Callers must pre-validate that bit ∈ [0, 255].
pub(super) fn temporal_bit_set(fp: &Fingerprint256, bit: usize) -> bool {
    match bit {
        0..=63 => (fp.block0 >> (bit as u32)) & 1 != 0,
        64..=127 => (fp.block1 >> ((bit - 64) as u32)) & 1 != 0,
        128..=191 => (fp.block2 >> ((bit - 128) as u32)) & 1 != 0,
        _ => (fp.block3 >> ((bit - 192) as u32)) & 1 != 0,
    }
}
