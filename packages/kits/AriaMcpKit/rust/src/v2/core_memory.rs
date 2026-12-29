//! Typed ARIA v2 core-memory operations.
//!
//! This is deliberately a narrow typed boundary.  It decodes the three v2
//! core-memory requests once, admits them against injected request context,
//! and calls an injected GeniusLocus/EstateCoordinator service.  It never
//! invokes `interface_tools`, `dispatch`, or a text/JSON runner.

mod context_for;
mod execute_file_memory;
mod execute_file_memory_under;
mod execute_memory_get;
mod execute_memory_get_under;
mod execute_memory_search;
mod execute_memory_search_under;
mod filed_memory_outcome;
mod meta_for;
mod nonempty;
mod request_limits;
mod run_file_memory;
mod run_memory_get;
mod serialize_uuid;
mod tool_names;
mod unsupported_value;
mod v2_answer_mode;
mod v2_answer_mode_impl;
mod v2_ceiling_source;
mod v2_compact_memory;
mod v2_content_kind;
mod v2_content_kind_impl;
mod v2_core_memory_dependencies;
mod v2_core_memory_operation;
mod v2_core_memory_service;
mod v2_exportability;
mod v2_exportability_impl;
mod v2_fetch_arguments;
mod v2_fetch_reference;
mod v2_file_memory_request;
mod v2_file_memory_request_impl;
mod v2_filed_memory;
mod v2_memory;
mod v2_memory_authorization;
mod v2_memory_clock;
mod v2_memory_depth;
mod v2_memory_depth_impl;
mod v2_memory_failure;
mod v2_memory_failure_impl;
mod v2_memory_get_request;
mod v2_memory_get_request_impl;
mod v2_memory_operation_context;
mod v2_memory_search_request;
mod v2_memory_search_request_impl;
mod v2_memory_search_result;
mod v2_placement;
mod v2_search_answer_block;
mod v2_search_door;
mod v2_search_filter;
mod v2_search_media_type;
mod v2_search_ordering;
mod v2_search_scoring;
mod v2_search_target;
mod v2_sensitivity;
mod v2_sensitivity_impl;
mod v2_tunnel_row;
#[cfg(test)]
mod context_for_tests;
#[cfg(test)]
mod execute_memory_get_under_tests;
#[cfg(test)]
mod execute_memory_search_tests;
#[cfg(test)]
mod execute_memory_search_under_tests;
#[cfg(test)]
mod test_support;

pub(crate) use execute_file_memory_under::execute_file_memory_under;
pub(crate) use execute_memory_get_under::execute_memory_get_under;
pub(crate) use execute_memory_search_under::execute_memory_search_under;
pub(crate) use v2_ceiling_source::V2CeilingSource;

pub use execute_file_memory::execute_file_memory;
pub use execute_memory_get::execute_memory_get;
pub use execute_memory_search::execute_memory_search;
pub use request_limits::{DEFAULT_SEARCH_LIMIT, MAX_GET_IDS, MAX_SEARCH_LIMIT, SUBJECT_LENGTH_CONTRACT};
pub use run_file_memory::run_file_memory;
pub use run_memory_get::run_memory_get;
pub use tool_names::{FILE_MEMORY_TOOL, MEMORY_GET_TOOL, MEMORY_SEARCH_TOOL};
pub use v2_answer_mode::V2AnswerMode;
pub use v2_compact_memory::V2CompactMemory;
pub use v2_content_kind::V2ContentKind;
pub use v2_core_memory_dependencies::V2CoreMemoryDependencies;
pub use v2_core_memory_operation::V2CoreMemoryOperation;
pub use v2_core_memory_service::V2CoreMemoryService;
pub use v2_exportability::V2Exportability;
pub use v2_fetch_arguments::V2FetchArguments;
pub use v2_fetch_reference::V2FetchReference;
pub use v2_file_memory_request::V2FileMemoryRequest;
pub use v2_filed_memory::V2FiledMemory;
pub use v2_memory::V2Memory;
pub use v2_memory_authorization::V2MemoryAuthorization;
pub use v2_memory_clock::V2MemoryClock;
pub use v2_memory_depth::V2MemoryDepth;
pub use v2_memory_failure::V2MemoryFailure;
pub use v2_memory_get_request::V2MemoryGetRequest;
pub use v2_memory_operation_context::V2MemoryOperationContext;
pub use v2_memory_search_request::V2MemorySearchRequest;
pub use v2_memory_search_result::V2MemorySearchResult;
pub use v2_placement::V2Placement;
pub use v2_search_answer_block::V2SearchAnswerBlock;
pub use v2_search_door::V2SearchDoor;
pub use v2_search_filter::V2SearchFilter;
pub use v2_search_media_type::V2SearchMediaType;
pub use v2_search_ordering::V2SearchOrdering;
pub use v2_search_scoring::V2SearchScoring;
pub use v2_search_target::V2SearchTarget;
pub use v2_sensitivity::V2Sensitivity;
pub use v2_tunnel_row::V2TunnelRow;
