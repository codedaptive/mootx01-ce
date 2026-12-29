use locus_kit::filter::Filter;

use super::{window, InvalidWindow};

/// ANDs the current call's window into an operation's base filter.
pub(crate) fn apply(filter: Filter) -> Result<Filter, InvalidWindow> {
    Ok(match window()? { Some(w) => w.apply(filter), None => filter })
}
