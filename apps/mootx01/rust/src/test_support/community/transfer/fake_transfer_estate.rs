//! `FakeTransferEstate`: a scripted transfer estate. It records each call as
//! an `EstateCall` and answers from the results a test sets.

use std::collections::{HashSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, Mutex};

use locus_kit::provenance::Sensitivity;
use uuid::Uuid;
use vault_kit::VaultExportScope;

use super::estate_call::EstateCall;
use crate::community::transfer::{CommunityTransferEstate, ExportFailure};

pub struct FakeTransferEstate {
    pub calls: Mutex<Vec<EstateCall>>,
    pub occupied: Mutex<VecDeque<Result<HashSet<Uuid>, String>>>,
    pub sensitivities: Mutex<Result<Vec<Sensitivity>, String>>,
    pub scoped_sensitivities: Mutex<Vec<(VaultExportScope, Result<Vec<Sensitivity>, String>)>>,
    pub imported: Mutex<Result<(usize, usize), String>>,
    pub exported: Mutex<Result<(usize, usize, usize), ExportFailure>>,
    pub on_commit: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl Default for FakeTransferEstate {
    fn default() -> Self {
        Self {
            calls: Mutex::new(Vec::new()),
            occupied: Mutex::new(VecDeque::new()),
            sensitivities: Mutex::new(Ok(vec![Sensitivity::Normal])),
            scoped_sensitivities: Mutex::new(Vec::new()),
            imported: Mutex::new(Ok((1, 0))),
            exported: Mutex::new(Ok((1, 0, 0))),
            on_commit: Mutex::new(None),
        }
    }
}

impl CommunityTransferEstate for FakeTransferEstate {
    fn occupied_lineage_ids(&self, _now_ms: i64) -> Result<HashSet<Uuid>, String> {
        self.calls.lock().unwrap().push(EstateCall::Occupied);
        self.occupied.lock().unwrap().pop_front().unwrap_or_else(|| Ok(HashSet::new()))
    }

    fn scope_sensitivities(&self, scope: VaultExportScope, _now_ms: i64) -> Result<Vec<Sensitivity>, String> {
        self.calls.lock().unwrap().push(EstateCall::Scope(scope));
        if let Some((_, result)) = self.scoped_sensitivities.lock().unwrap().iter().find(|(key, _)| *key == scope) {
            return result.clone();
        }
        self.sensitivities.lock().unwrap().clone()
    }

    fn import_seed(&self, path: &Path, now_ms: i64) -> Result<(usize, usize), String> {
        self.calls.lock().unwrap().push(EstateCall::Import(path.to_owned(), now_ms));
        let callback = self.on_commit.lock().unwrap().clone();
        if let Some(callback) = callback { callback(); }
        self.imported.lock().unwrap().clone()
    }

    fn export(&self, file: &Path, scope: VaultExportScope, now_ms: i64) -> Result<(usize, usize, usize), ExportFailure> {
        self.calls.lock().unwrap().push(EstateCall::Export(file.to_owned(), scope, now_ms));
        let callback = self.on_commit.lock().unwrap().clone();
        if let Some(callback) = callback { callback(); }
        self.exported.lock().unwrap().clone()
    }
}
