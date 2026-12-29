//! Typed, snapshot-backed v2 memory enumeration.
//!
//! Operation advertisement and estate routing belong to the selected surface
//! (`surface.rs`). The provider boundary must capture a complete immutable
//! inventory; it must never adapt a paged query or a runner result.

mod canonical_json;
mod cursor_session;
mod cursor_session_impl;
mod cursor_state;
mod limits;
mod memory_list_authorization;
mod memory_list_cursor_store;
mod memory_list_cursor_store_impl;
mod memory_list_error;
mod memory_list_error_impl;
mod memory_list_filter;
mod memory_list_filter_impl;
mod memory_list_page;
mod memory_list_projection;
mod memory_list_request;
mod memory_list_request_impl;
mod memory_list_scope;
mod memory_list_service;
mod memory_list_service_impl;
mod memory_list_snapshot;
mod memory_list_snapshot_provider;
mod memory_list_snapshot_row;
mod memory_list_tool;
mod ordered_rows;
mod revision;
mod validate_snapshot;

pub use limits::{
    CURSOR_MAX_PER_AUTHORIZATION, CURSOR_MAX_SERIALIZED_BYTES, CURSOR_MAX_SERVER_WIDE, CURSOR_TTL_MILLIS,
    MEMORY_LIST_DEFAULT_LIMIT, MEMORY_LIST_MAX_LIMIT, SNAPSHOT_MAX_ROWS_PER_TABLE, SNAPSHOT_MAX_SERIALIZED_BYTES,
};
pub use memory_list_authorization::MemoryListAuthorization;
pub(crate) use memory_list_cursor_store::MemoryListCursorStore;
pub use memory_list_error::MemoryListError;
pub use memory_list_filter::MemoryListFilter;
pub use memory_list_page::MemoryListPage;
pub use memory_list_projection::MemoryListProjection;
pub use memory_list_request::MemoryListRequest;
pub use memory_list_service::MemoryListService;
pub use memory_list_snapshot::MemoryListSnapshot;
pub use memory_list_snapshot_provider::MemoryListSnapshotProvider;
pub use memory_list_snapshot_row::MemoryListSnapshotRow;
pub use memory_list_tool::MEMORY_LIST_TOOL;
