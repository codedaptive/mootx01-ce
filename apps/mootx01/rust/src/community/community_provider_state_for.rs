//! `community_provider_state_for`: the daemon's live identity for the served
//! estate (Swift CommunityResidentMain+runProduction.swift:61, CommunityEstateHost+OpenEstate.swift:121).

use genius_locus_kit::EstateHandle;
use uuid::Uuid;

use super::contract::CommunityProviderState;

/// A fresh instance id on every call, so each daemon start reports its own and
/// none is persisted, and the estate id the handle carries (S-531).
pub fn community_provider_state_for(handle: &EstateHandle) -> CommunityProviderState {
    CommunityProviderState::new(Uuid::new_v4(), Uuid::from_bytes(handle.estate_uuid))
}

#[cfg(test)] #[path = "community_provider_state_for_tests.rs"] mod tests;
