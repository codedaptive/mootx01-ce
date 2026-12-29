// composition_grid/is_known.rs
//
// The `is_known` function.

use super::all;

/// True when `name` is a known composition in the grid. The ARIA boundary uses
/// it to fail closed on an unknown composition arg. The recipe's `named` still
/// degrades to `text`.
pub fn is_known(name: &str) -> bool {
    all().iter().any(|c| c.name == name)
}
