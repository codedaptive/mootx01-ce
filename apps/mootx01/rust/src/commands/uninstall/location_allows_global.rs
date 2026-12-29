//! The `--location` scope check the uninstall paths share: whether a removal may touch the global scope.

use crate::cli::Location;

pub(super) fn location_allows_global(location: Option<Location>) -> bool {
    !matches!(location, Some(Location::Local))
}
