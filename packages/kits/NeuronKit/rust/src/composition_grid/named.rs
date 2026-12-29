// composition_grid/named.rs
//
// The `named` function.

use crate::reduction_composition::ReductionComposition;

use super::DEFAULT_NAME;
use super::by_name::by_name;

/// Look up a composition by name. Returns the default (`text`) when the name is
/// unknown or `None`, so a caller passing a bad name degrades to the current
/// behavior rather than failing.
pub fn named(name: Option<&str>) -> ReductionComposition {
    match name {
        None => by_name(DEFAULT_NAME),
        Some(n) => by_name(n),
    }
}
