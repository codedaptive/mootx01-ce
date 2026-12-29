use super::{VaultJobKind, VaultJobResult};

/// Immediate typed receipt returned by the shared export/import cores.  The
/// v2 mobility layer projects it directly, without rendering text and reading
/// it back.
#[derive(Debug, Clone)]
pub struct VaultJobLaunch {
    pub job_id: uuid::Uuid,
    pub kind: VaultJobKind,
    pub vault_path: String,
    pub scope: Option<String>,
    pub note_count: Option<usize>,
    pub datasets_processed: usize,
    pub warnings: Vec<String>,
    pub result: VaultJobResult,
}
