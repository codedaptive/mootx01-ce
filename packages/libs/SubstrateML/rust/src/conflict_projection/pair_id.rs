//! `pair_id`: the pair-order-invariant result identity.

use super::sha256_hex;

/// Pair-order-invariant result identity (SUBSTRATEML_SPEC §5.27, Canonical
/// serialization).
pub fn pair_id(a: &str, b: &str) -> String {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    sha256_hex(&format!("dcp1|pair|{lo}+{hi}"))
}
