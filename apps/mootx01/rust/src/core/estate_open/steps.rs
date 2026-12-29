//! `STEPS`, the step list both ports declare for the estate-open funnel.

// ---------------------------------------------------------------------------
// Step list (parity constant — both ports declare the same list)
// ---------------------------------------------------------------------------

/// The ordered step names that `catalog()` executes.
///
/// Both port lists are verified against
/// `Tests/Fixtures/estate_open_steps.json` in each port's test suite.
pub const STEPS: [&str; 2] = ["windows_base_adoption", "catalog_open"];

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;
