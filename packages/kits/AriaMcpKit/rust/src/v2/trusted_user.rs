//! `TrustedUser`: the typed identity of the user, the one caller the
//! user-only checks of the memory mutation service let through.

// The type's file carries the type's name, so the module repeats its parent's.
#[allow(clippy::module_inception)]
mod trusted_user;
mod trusted_user_impl;

pub use trusted_user::TrustedUser;
