use crate::community::contract::CommunityDispatch;
use crate::community::estate_lifecycle::EstateOpenFailure;
use std::sync::{Arc, atomic::AtomicUsize};
use tempfile::TempDir;

use super::fake_opener::FakeOpener;
use super::make_dispatch::make_dispatch;

pub(super) fn scripted(failure: Option<EstateOpenFailure>) -> (TempDir, Arc<FakeOpener>, CommunityDispatch) {
    let dir = tempfile::tempdir().unwrap();
    let opener = Arc::new(FakeOpener { path: dir.path().join("estate.sqlite"), calls: AtomicUsize::new(0), failure });
    let d = make_dispatch(&dir, opener.clone());
    (dir, opener, d)
}
