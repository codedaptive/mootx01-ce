//! `GLKHydrationResult`: Admitted by-ID hydration rows and a sensitivity-only count; no rejected
//! IDs.

use super::*;

/// Admitted by-ID hydration rows and a sensitivity-only count; no rejected IDs.
#[derive(Debug, Clone)]
pub struct GLKHydrationResult {
    pub drawers: Vec<Drawer>,
    pub withheld_by_sensitivity: usize,
}
