use super::{ExportJobResult, ImportJobResult};

/// The payload of a completed vault job.
#[derive(Debug, Clone)]
pub enum VaultJobResult {
    Imported(ImportJobResult),
    Exported(ExportJobResult),
}
