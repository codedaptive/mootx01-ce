//! `dispatch`: an identity dispatch with no lifecycle.

use crate::community::contract::{CommunityDispatch, CommunityProviderState};
use uuid::Uuid;

pub fn dispatch() -> CommunityDispatch {
    CommunityDispatch::new(
        CommunityProviderState::new(
            Uuid::parse_str("10000000-0000-0000-0000-000000000001").unwrap(),
            Uuid::parse_str("10000000-0000-0000-0000-000000000002").unwrap(),
        ),
        None,
    )
}
