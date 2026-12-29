//! `community_layout_dir`: the directory that holds the community daemon's
//! estate-lifecycle sidecars, `review-state.json` and `transfer-jobs.json`
//! (S-531; Swift CLI SPEC :1025-1027), and the manager lane's
//! `manager-lane-verifier.json` and `manager-lane-setup.challenge`.

use std::path::PathBuf;

use genius_locus_kit::EstateCatalog;

use super::community_layout_dir_under::community_layout_dir_under;

/// The `community-daemon` folder inside the estate catalog's configuration
/// directory, beside `estatecatalog.json`.
pub fn community_layout_dir() -> PathBuf {
    community_layout_dir_under(&EstateCatalog::configuration_directory())
}
