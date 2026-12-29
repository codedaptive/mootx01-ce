use super::*;

/// `access` with its exportability private (raw 0) when its sensitivity is
/// secret (raw 48) and its exportability public (raw 32), the combination I-22
/// forbids (`check_forbidden_combinations`); unchanged otherwise. A floor is a
/// lower bound that every later re-grade merges with: one holding I-22 would
/// turn each of those merges into a refusal that rolls back the source's write,
/// so a floor never holds it.
pub fn without_i22(access: i64) -> i64 {
    if (access >> 6) & 63 == 48 && is_public(access) { access & !(63 << 12) } else { access }
}
