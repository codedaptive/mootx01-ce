//! `Scratch`: a layout directory, a target directory and a
//! `FakeTransferEstate`, with the coordinator over them.

use std::sync::Arc;

use serde_json::{json, Value};
use tempfile::TempDir;

use super::estate_call::EstateCall;
use super::fake_transfer_estate::FakeTransferEstate;
use super::fixed_clock::fixed_clock;
use crate::community::transfer::{CommunityTransferCoordinator, TransferJobRunner};

pub struct Scratch {
    pub layout: TempDir,
    pub target: TempDir,
    pub estate: Arc<FakeTransferEstate>,
}
impl Scratch {
    pub fn new() -> Self {
        Self { layout: tempfile::tempdir().unwrap(), target: tempfile::tempdir().unwrap(), estate: Arc::new(FakeTransferEstate::default()) }
    }
    pub fn coordinator(&self, runner: Arc<dyn TransferJobRunner>) -> Arc<CommunityTransferCoordinator> {
        Arc::new(CommunityTransferCoordinator::new(self.estate.clone(), runner, self.layout.path().to_owned(), Arc::new(fixed_clock)))
    }
    pub fn bookmark(&self) -> Vec<u8> { format!("file://{}", self.target.path().display()).into_bytes() }
    pub fn seed(&self, records: Value) -> Vec<u8> {
        let path = self.target.path().join("seed.json");
        std::fs::write(&path, json!({"format_version":1,"name":"test","records":records,"facts":[],"tunnels":[]}).to_string()).unwrap();
        format!("file://{}", path.display()).into_bytes()
    }
    pub fn sidecar(&self, id: &str) -> Value {
        let bytes = std::fs::read(self.layout.path().join("transfer-jobs.json")).unwrap();
        serde_json::from_slice::<Value>(&bytes).unwrap()["jobs"][id].clone()
    }
    pub fn calls(&self) -> Vec<EstateCall> { self.estate.calls.lock().unwrap().clone() }
}
