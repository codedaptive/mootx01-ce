//! `constant_time_equal`: the byte comparison the gate uses for secrets.

/// True when both inputs hold the same bytes, in a time that does not depend
/// on where they differ. Lengths are compared first: every secret compared
/// here (a StoredKey, a token hash, a setup code) has a fixed, public length.
pub(super) fn constant_time_equal(lhs: &[u8], rhs: &[u8]) -> bool {
    lhs.len() == rhs.len() && lhs.iter().zip(rhs).fold(0u8, |acc, (a, b)| acc | (a ^ b)) == 0
}

#[cfg(test)] #[path = "constant_time_equal_tests.rs"] mod tests;
