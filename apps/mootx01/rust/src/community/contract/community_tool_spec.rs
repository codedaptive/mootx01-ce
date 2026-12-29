//! `CommunityToolSpec`: one community tool's listing.
//!
//! No test file of its own: a plain record with no behaviour;
//! `community_dispatch_tests.rs` and
//! tests/integration/community_contract_dispatch/community_dispatch.rs cover
//! the listing.

use serde_json::Value;

/// One tool's listing: name, description and its input and output JSON schemas.
#[derive(Debug, Clone, PartialEq)]
pub struct CommunityToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub output_schema: Value,
}
