//! Estate-close tests.
//!
//! Reopening an estate must not resurrect its subject producer (`reopen`).
//! Every per-estate registry `EstateCoordinator::declared_registry_names`
//! lists is either filled before `close`, on a provisioned or a frozen estate,
//! or named in the test's `not_populated` list, and `close` leaves none of the
//! filled ones holding its estate's handle (`registries`). Twin of Swift
//! `EstateCloseCompletenessTests`.
//! Closing an estate clears its installed recall settings slot and in-force values without disturbing another estate's (`recall_settings`).

mod populate;
mod recall_settings;
mod registries;
mod reopen;
mod stubs;
mod support;
