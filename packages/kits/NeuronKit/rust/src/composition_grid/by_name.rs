// composition_grid/by_name.rs
//
// The `by_name` function.

use crate::reduction_composition::ReductionComposition;

use super::{DEFAULT_NAME, all};

pub(super) fn by_name(name: &str) -> ReductionComposition {
    let grid = all();
    grid.iter()
        .find(|c| c.name == name)
        .cloned()
        .unwrap_or_else(|| {
            grid.iter()
                .find(|c| c.name == DEFAULT_NAME)
                .cloned()
                .expect("the grid always contains the default composition")
        })
}
