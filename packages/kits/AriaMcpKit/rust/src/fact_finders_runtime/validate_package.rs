//! `validate_package`: a finder package validated as activation does, nothing loaded.
use super::{load_finder_package, member_descriptors};
use model_runtime_kit::protocol::runtime_failure_name;
use std::path::Path;

pub(in crate::process_model_runtime) fn validate_package(directory: &Path) -> Result<(), String> {
    let package = load_finder_package(directory, None)?;
    member_descriptors(&package).map(|_| ())
        .map_err(|failure| format!("a finder member is refused ({})", runtime_failure_name(&failure)))
}
