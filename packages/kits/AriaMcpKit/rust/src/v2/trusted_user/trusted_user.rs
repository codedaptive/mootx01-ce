//! `TrustedUser`: the sealed identity type of the user.

/// The user, as a caller of the memory mutation service.
///
/// Only a value of this type passes a user-only check
/// (`V2CallerBinding::is_user`): no string, whatever it spells, does. Its one
/// field is visible only inside `v2::trusted_user` and the type has no public
/// constructor outside a
/// `test-seams` build, so code outside this crate holds one only as a copy of
/// a value this crate issued. The crate issues it to a manager session at
/// `NO_GRANT` on the user's decisions; the public lane never holds one.
///
/// A struct literal outside the crate does not compile:
///
/// ```compile_fail,E0451
/// let user = aria_mcp::v2::trusted_user::TrustedUser { _sealed: () };
/// ```
///
/// Nor does the crate's issuer:
///
/// ```compile_fail,E0624
/// let user = aria_mcp::v2::trusted_user::TrustedUser::issue();
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedUser {
    pub(super) _sealed: (),
}
