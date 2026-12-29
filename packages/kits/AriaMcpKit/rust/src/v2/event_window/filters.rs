use locus_kit::filter::Filter;

use super::{window, InvalidWindow};

/// The window's frame predicates for the current call, empty when none.
pub(crate) fn filters() -> Result<Vec<Filter>, InvalidWindow> {
    Ok(window()?.map(|w| w.filters()).unwrap_or_default())
}
