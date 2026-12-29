//! The `--location` scope check the uninstall paths share: whether a removal may touch the local scope.

use crate::cli::Location;

pub(super) fn location_allows_local(location: Option<Location>) -> bool {
    !matches!(location, Some(Location::Global))
}
