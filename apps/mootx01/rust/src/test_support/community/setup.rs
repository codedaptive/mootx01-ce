//! `setup`: a temporary layout directory, a `FakeOpener` over its
//! `estate.sqlite`, and the dispatch over them.

use crate::community::contract::CommunityDispatch;
use crate::community::estate_lifecycle::EstateOpenFailure;
use std::sync::Arc;
use tempfile::TempDir;

use super::fake_opener::FakeOpener;
use super::scripted::scripted;

pub fn setup(fail: bool) -> (TempDir, Arc<FakeOpener>, CommunityDispatch) {
    scripted(fail.then_some(EstateOpenFailure::CorruptManifest))
}
