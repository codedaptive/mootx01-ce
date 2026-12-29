//! commands/required_models/required_models_type.rs — the `RequiredModels` step for one share slot (`_type`: a file
//! named `required_models.rs` here would repeat its parent module's name).

use std::path::PathBuf;

use super::GitHubAccess;
use crate::commands::models::Fetch;

/// The required-model step for one share slot.
pub struct RequiredModels {
    /// The installed share slot this step fills.
    pub models_dir: PathBuf,
    /// Release payload models directories tried before a fetch, in order; one
    /// equal to `models_dir` is skipped.
    pub payload_dirs: Vec<PathBuf>,
    /// The GitHub repository slug the release assets come from.
    pub repo: String,
    pub fetch: Fetch,
    pub github: Box<dyn GitHubAccess>,
}
