//! core/estate_open.rs — index of the one call every command makes to open the
//! estate catalog; the pieces live in `core/estate_open/`.
//!
//! Both ports execute the same two steps in the same order:
//!
//!   (a) `windows_base_adoption`: move a pre-catalog Windows base directory
//!       into the catalog's base before the catalog can open. On non-Windows
//!       hosts and on already-adopted machines this is a fast no-op.
//!
//!   (b) `catalog_open`: `EstateCatalog::open()` or `EstateCatalog::open_selecting()`
//!       when a name or path is given.
//!
//! Both ports declare the same step list (`STEPS` here, `EstateOpen.steps` in
//! Swift). The parity test reads `Tests/Fixtures/estate_open_steps.json` and
//! verifies both lists match. A mutation that adds, removes, or reorders a
//! step must update the constant, the fixture, and both tests.
//!
//! The adoption logic lives in `core::estate_adoption`; this module is the
//! thin command-layer funnel that combines adoption + open into one call so
//! command code does not need to hold both steps in view.

mod catalog;
mod steps;

pub use catalog::catalog;
pub use steps::STEPS;
