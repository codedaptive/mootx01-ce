//! Estate-level primitive types.
//!
//! `RowID`, `OwnerCredentials`, `LatticeAnchor`, and `EstateError`
//! carry no internal LocusKit dependencies, so other modules build on them.

mod estate_error;
mod estate_error_display;
mod estate_error_eq;
mod estate_error_error;
mod identity_key_unavailable_reason;
mod lattice_anchor;
mod lattice_anchor_new;
mod owner_credentials;
mod owner_credentials_new;
mod row_id;

pub use estate_error::EstateError;
pub use identity_key_unavailable_reason::IdentityKeyUnavailableReason;
pub use lattice_anchor::LatticeAnchor;
pub use owner_credentials::OwnerCredentials;
pub use row_id::RowID;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests;
