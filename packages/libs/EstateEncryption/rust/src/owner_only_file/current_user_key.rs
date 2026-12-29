//! The pure decisions of the `HKEY_CURRENT_USER` key pair, tested on every
//! host: the restrict's ordered checks on its one opened key
//! (`restrict_open_key`, through `OpenKeySecurity`), and what a registry
//! status says (`registry_open_outcome`, `registry_link_outcome`).

#[cfg(any(windows, test))]
mod open_key_security;
#[cfg(any(windows, test))]
mod registry_link_outcome;
#[cfg(test)]
mod registry_link_outcome_tests;
#[cfg(any(windows, test))]
mod registry_open_outcome;
#[cfg(test)]
mod registry_open_outcome_tests;
#[cfg(any(windows, test))]
mod restrict_open_key;
#[cfg(test)]
mod restrict_open_key_tests;

#[cfg(windows)]
pub(crate) use open_key_security::OpenKeySecurity;
#[cfg(windows)]
pub(crate) use registry_link_outcome::registry_link_outcome;
#[cfg(windows)]
pub(crate) use registry_open_outcome::registry_open_outcome;
#[cfg(windows)]
pub(crate) use restrict_open_key::restrict_open_key;
