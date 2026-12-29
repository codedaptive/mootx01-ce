//! `PRODUCTION_ITERATIONS`: the manager lane's PBKDF2 count.

/// 600,000 iterations: the OWASP 2023 figure for PBKDF2-HMAC-SHA256, so each
/// guess at a stolen verifier costs an attacker that many HMAC rounds. The
/// only count a gate built with it accepts and advertises.
pub const PRODUCTION_ITERATIONS: u32 = 600_000;

#[cfg(test)] #[path = "production_iterations_tests.rs"] mod tests;
