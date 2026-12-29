//! `CommunityProviderState`: the daemon's live identity.
//!
//! No test file of its own: a plain record and its field-wise constructor;
//! `dispatch_tests.rs` covers how the identity tool reports it.

use uuid::Uuid;

/// The daemon's live identity, reported by `moot_community_contract_identity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommunityProviderState {
    pub instance_identifier: Uuid,
    pub estate_identifier: Uuid,
}

impl CommunityProviderState {
    pub fn new(instance_identifier: Uuid, estate_identifier: Uuid) -> Self {
        Self { instance_identifier, estate_identifier }
    }
}
