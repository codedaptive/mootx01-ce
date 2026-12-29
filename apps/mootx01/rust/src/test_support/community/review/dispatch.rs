//! `dispatch`: a dispatch with no coordinators, for the review routes.

use uuid::Uuid;

use crate::community::contract::{CommunityDispatch, CommunityProviderState};

pub fn dispatch() -> CommunityDispatch {
    CommunityDispatch::new(CommunityProviderState::new(Uuid::from_u128(1), Uuid::from_u128(2)), None)
}
