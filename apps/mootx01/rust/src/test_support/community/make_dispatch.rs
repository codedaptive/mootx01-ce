//! `make_dispatch`: the dispatch over an estate-lifecycle coordinator on
//! `dir` and `opener`.

use crate::community::contract::{CommunityDispatch, CommunityProviderState};
use crate::community::estate_lifecycle::EstateLifecycleCoordinator;
use std::sync::Arc;
use tempfile::TempDir;
use uuid::Uuid;

use super::fake_opener::FakeOpener;

pub fn make_dispatch(dir: &TempDir, opener: Arc<FakeOpener>) -> CommunityDispatch {
    let coordinator = Arc::new(EstateLifecycleCoordinator::new(opener, dir.path().to_path_buf()));
    CommunityDispatch::new(CommunityProviderState::new(Uuid::nil(), Uuid::nil()), Some(coordinator))
}
