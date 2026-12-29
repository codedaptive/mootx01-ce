use std::path::PathBuf;

/// The production steps for the binary at `binary` (the installed one, whose
/// share slot receives the required models), copying the required models from
/// `payload_dirs` when a copy there verifies, and places the model notices file
/// from `payload_dirs`.
pub struct ProductionSteps {
    pub home: PathBuf,
    pub binary: PathBuf,
    pub payload_dirs: Vec<PathBuf>,
}
