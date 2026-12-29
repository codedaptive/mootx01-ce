//! Production lower-kit adapter for the typed v2 memory-list service.
//!
//! The selected surface supplies admission through `MemoryListAuthorizationAuthority`.
//! This adapter owns only the bounded capture, strict Locus interpretation, and
//! complete authorized projection; it never calls a runner or a paged query.

mod aria_memory_list_snapshot_provider;
mod aria_memory_list_snapshot_provider_memory_list_snapshot_provider;
mod aria_memory_list_snapshot_provider_new;
mod call_event_window;
mod inventory_unavailable;
mod memory_list_authorization_authority;
mod memory_list_authorized_context;
mod memory_list_authorized_context_impl;
mod project_complete_inventory;
mod project_entry;
mod public_projection;
#[cfg(test)]
mod memory_list_snapshot_provider_tests;

pub use aria_memory_list_snapshot_provider::AriaMemoryListSnapshotProvider;
pub use call_event_window::CallEventWindow;
pub use memory_list_authorization_authority::MemoryListAuthorizationAuthority;
pub use memory_list_authorized_context::MemoryListAuthorizedContext;
pub(crate) use public_projection::public_projection;
