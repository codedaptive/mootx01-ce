//! The two constructors of `TrustedUser`: the crate's issuer and the
//! `test-seams` one.

use super::TrustedUser;

impl TrustedUser {
    /// The user; only the manager lane's caller binding and this crate's own
    /// unit tests call it.
    pub(crate) fn issue() -> Self {
        TrustedUser { _sealed: () }
    }

    /// The user for this crate's `rust/tests` programs. Compiled only with the
    /// `test-seams` feature; in this repository only this crate's own
    /// dev-dependency enables it, but any crate that enables the feature on
    /// its dependency gets this constructor.
    #[cfg(feature = "test-seams")]
    pub fn for_testing() -> Self {
        TrustedUser { _sealed: () }
    }
}
