// Pieces name `super::models::system_fetch` and `super::model_notices::place`;
// these imports are what those paths resolve to from inside them.
use super::{model_notices, models};


/// The text of `distribution/required-models.tsv`, the one list both ports,
/// both install scripts and the release tooling read.
pub const REQUIRED_MODELS_TSV: &str = include_str!("../../../../../distribution/required-models.tsv");

mod asset_url;
mod compile_line;
mod constants;
mod credentialed_fetch;
mod directory_digest;
mod edition;
mod fetch_with_credentials;
mod github_access;
mod github_api_response;
mod install_required_models;
mod install_required_models_with;
mod outcome;
mod package;
mod packages;
mod parse;
mod payload_dirs_of;
mod pin;
mod recall_compression_values;
mod recall_key_outcome;
mod recall_key_outcomes;
mod refusal;
mod repo;
mod repository;
mod required_encoder;
mod required_models_impl;
mod required_models_type;
mod set_recall_compression;
mod system_github_access;
mod verify;
mod write_recall_compression;

pub use asset_url::asset_url;
pub use compile_line::compile_line;
pub use constants::{MAXIMUM_ARCHIVE_BYTES, PAYLOAD_DIR_ENV, THIS_PLATFORM};
pub use credentialed_fetch::CredentialedFetch;
pub use directory_digest::directory_digest;
pub use edition::Edition;
pub use github_access::GitHubAccess;
pub use github_api_response::GitHubApiResponse;
pub use install_required_models::install_required_models;
pub use install_required_models_with::install_required_models_with;
pub use outcome::Outcome;
pub use package::Package;
pub use packages::packages;
pub use parse::parse;
pub use payload_dirs_of::payload_dirs_of;
pub use pin::Pin;
pub(crate) use recall_compression_values::recall_compression_values;
pub(crate) use recall_key_outcome::RecallKeyOutcome;
pub(crate) use recall_key_outcomes::recall_key_outcomes;
pub use repo::repo;
pub use repository::repository;
pub use required_encoder::RequiredEncoder;
pub use required_models_type::RequiredModels;
pub(crate) use set_recall_compression::set_recall_compression;
pub use system_github_access::SystemGitHubAccess;
pub use verify::verify;
pub(crate) use write_recall_compression::write_recall_compression;

#[cfg(test)]
mod tests;
