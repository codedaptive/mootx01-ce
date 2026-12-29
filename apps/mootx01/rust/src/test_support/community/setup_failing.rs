use crate::community::contract::CommunityDispatch;
use crate::community::estate_lifecycle::EstateOpenFailure;
use std::sync::Arc;
use tempfile::TempDir;

use super::fake_opener::FakeOpener;
use super::scripted::scripted;

pub fn setup_failing(failure: EstateOpenFailure) -> (TempDir, Arc<FakeOpener>, CommunityDispatch) {
    scripted(Some(failure))
}
