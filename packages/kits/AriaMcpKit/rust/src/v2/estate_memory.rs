//! Direct estate adapter for the typed ARIA v2 core-memory operations.

mod admit_search_hits;
mod admit_selected_drawers;
mod canonical_uuid_str;
mod confirmation_wire;
mod content_kind;
mod estate_v2_memory_service;
mod estate_v2_memory_service_impl;
mod estate_v2_memory_service_v2_core_memory_service;
mod exportability;
mod failure;
mod parse_iso8601_ms;
mod placeholder_fetch;
mod placement_failure;
mod recall_frame;
mod record_read_under_grant;
mod sensitivity;
mod sensitivity_ceiling;
mod v2_sensitivity;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod confirmation_wire_tests;
#[cfg(test)]
mod estate_v2_memory_service_tests;

pub use estate_v2_memory_service::EstateV2MemoryService;
