//! `JobSidecar`: the top level of `transfer-jobs.json`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::persisted_job::PersistedJob;

/// `{"jobs": {"<jobID>": PersistedJob}}`, Swift's Codable `JobSidecar`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct JobSidecar {
    pub(super) jobs: HashMap<String, PersistedJob>,
}

#[cfg(test)] #[path = "job_sidecar_tests.rs"] mod tests;
