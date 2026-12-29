//! commands/required_models/repo.rs — `repository` with `MOOTX01_REPO` and this build's edition.

use super::{repository, Edition};

/// `repository` with `MOOTX01_REPO` and this build's edition.
pub fn repo() -> String {
    repository(std::env::var("MOOTX01_REPO").ok().as_deref(), Edition::current())
}
