//! Community contract identity, the MCP result envelope, argument parsing
//! and the dispatch of the identity, estate-lifecycle, review, Obsidian,
//! transfer and LAN tools. Rust twin of
//! apps/mootx01/Sources/MootCommunityDaemon/CommunityContractDispatch.swift and
//! CommunityContractConstants.swift: same tool names, schemas, outputs and
//! error texts. Each item is its own file under `contract/`;
//! `CommunityDispatch::dispatch` is its own `impl` file beside the type.
//!
//! No test file of its own: it holds only module declarations and re-exports.

mod community_dispatch;
mod community_provider_state;
mod community_tool_spec;
mod contract_constants;
mod dispatch;
mod empty_schema;
mod invalid_params;
mod mcp_envelope;
mod parse_wire_uuid;
mod sorted_json_text;
mod validate_empty;

pub use community_dispatch::CommunityDispatch;
pub use community_provider_state::CommunityProviderState;
pub use community_tool_spec::CommunityToolSpec;
pub use contract_constants::{CONTRACT_ID, CONTRACT_VERSION, FIXTURE_DIGEST, FIXTURE_DIGEST_ALGORITHM};
pub use mcp_envelope::mcp_envelope;
pub use parse_wire_uuid::parse_wire_uuid;
pub use sorted_json_text::sorted_json_text;
#[cfg(feature = "amk-community-hook")]
pub(crate) use contract_constants::TOOL_PREFIX;
pub(crate) use empty_schema::empty_schema;
pub(crate) use invalid_params::invalid_params;
pub(crate) use validate_empty::validate_empty;
