//! `V2VaultJobRequest`: the `moot_vault_job` arguments.

use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct V2VaultJobRequest { pub job_id: Uuid }
