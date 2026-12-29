use crate::community::estate_lifecycle::{CommunityEstateOpener, EstateOpenFailure};
use std::{fs, path::PathBuf, sync::atomic::{AtomicUsize, Ordering}};
use uuid::Uuid;

use super::community_fake_constants::ESTATE;

pub struct FakeOpener {
    pub(super) path: PathBuf,
    pub calls: AtomicUsize,
    pub(super) failure: Option<EstateOpenFailure>,
}
impl CommunityEstateOpener for FakeOpener {
    fn database_path(&self) -> PathBuf { self.path.clone() }
    fn open_estate(&self) -> Result<Uuid, EstateOpenFailure> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if let Some(failure) = self.failure { return Err(failure); }
        fs::write(&self.path, b"fake estate").unwrap();
        Ok(Uuid::parse_str(ESTATE).unwrap())
    }
}
