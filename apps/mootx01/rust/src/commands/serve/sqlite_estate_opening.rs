//! commands/serve/sqlite_estate_opening.rs — `sqlite_estate_opening`, a base opening with the serve's residency hint.

use aria_mcp::estate_registry::EstateOpening;
use persistence_kit::ResidencyHint;

pub(super) fn sqlite_estate_opening(base: EstateOpening, hint: ResidencyHint) -> EstateOpening {
    EstateOpening { residency_hint: hint, ..base }
}
