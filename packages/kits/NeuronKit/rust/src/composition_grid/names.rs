// composition_grid/names.rs
//
// The `names` function.

use super::all;

/// All composition names in grid order (the gauntlet column ids).
pub fn names() -> Vec<String> {
    all().into_iter().map(|c| c.name).collect()
}
