//! commands/model_notices.rs — the model licence notices file,
//! THIRD_PARTY_MODEL_NOTICES.txt, placed in the share slot's models directory
//! (`<prefix>/share/mootx01/models/`) by the install routine's required-models
//! step, after the packages. The Swift twin is `ModelNotices.swift`; both print
//! the same lines.
//!
//! The source is a release payload's models directory (the extracted release
//! archive's `share/mootx01/models/`, or the installed layout, the share
//! directory one level above the source binary's own directory): the same
//! payload list `RequiredModels` takes. The macOS .pkg carries the file at
//! `bin/share/mootx01/models`, beside the binary (the `<dir>/share/mootx01/models`
//! layout). The source binary's symlinks are resolved first, so a launch
//! through a PATH link also finds a payload placed beside the real binary. The
//! per-model release assets alone carry no notices, so an install with no
//! payload has no source: the step warns and goes on. The outcome never
//! changes the step's success value.
//!
//! Placement is atomic: the source is copied to a `.staging-notices-` sibling
//! in the models directory, then renamed over the target. On any failure the
//! temporary is removed and the earlier target is left as it was.

use std::path::{Path, PathBuf};

use super::payload_file_outcome::PayloadFileOutcome;
use super::place_payload_file::place_payload_file;

/// The notices file's name, in the payload and in the models directory.
pub const FILE_NAME: &str = "THIRD_PARTY_MODEL_NOTICES.txt";
pub(super) const MISSING_DETAIL: &str = " (the model release assets do not)";

pub fn place(models_dir: &Path, payload_dirs: &[PathBuf]) -> PayloadFileOutcome {
    place_payload_file(models_dir, FILE_NAME, "notices", payload_dirs)
}

#[cfg(test)]
#[path = "model_notices_tests.rs"]
mod tests;
