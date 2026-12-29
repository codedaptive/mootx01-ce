//! commands/preference/open_estate_type.rs — the `OpenEstate` struct `open_estate` returns
//! (`_type`: its snake_case name is the function's, which holds `open_estate.rs`).

use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// A coordinator holding exactly one estate open for the life of the command.
pub(crate) struct OpenEstate {
    pub(crate) coordinator: EstateCoordinator,
    pub(crate) handle: EstateHandle,
}
