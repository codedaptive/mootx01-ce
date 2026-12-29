//! Tool list projection over the v2 catalog.
//!
//! The canonical tool surface is defined by `crate::v2::catalog`. This module
//! holds the two environment-reading helpers (`vault_enabled`,
//! `memory_enabled`) that dispatcher/dispatcher_construction.rs and v2/catalog.rs call, plus the
//! `build_tool_list` reader. Admission keys belong to `SelectedSurface`.
//!
//! One item per file under `tool_list/`; this file declares them and
//! re-exports each at its `crate::tool_list::` path.

mod build_tool_list;
mod memory_enabled;
mod vault_enabled;

pub use build_tool_list::build_tool_list;
pub use memory_enabled::memory_enabled;
pub use vault_enabled::vault_enabled;
