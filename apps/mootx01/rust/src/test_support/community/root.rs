//! `root`: the community-1.1 contract folder.

use std::path::PathBuf;

pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Contracts/community-1.1")
}
