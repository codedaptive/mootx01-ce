//! `V2VaultJobResult`: a vault job's status.

use uuid::Uuid;

use super::V2VaultJobTerminal;

#[derive(Debug, Clone, PartialEq, Eq)] pub struct V2VaultJobResult {
    pub job_id: Uuid,
    pub kind: String,
    pub vault: String,
    pub status: String,
    pub elapsed_millis: u64,
    pub terminal: Option<V2VaultJobTerminal>,
}
