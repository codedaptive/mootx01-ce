//! `InstallBundle`, the decoded embedded install bundle; its impl lives in `core/depth/install_bundle/`.

use std::collections::BTreeMap;

use super::InstallMapHost;

mod methods;

/// The committed, embedded install bundle (compact JSON). Self-contained: the
/// installed binary carries the skill, the host map, and every package.
const INSTALL_BUNDLE_JSON: &str = include_str!("../../embedded/install-bundle-v2.json");

/// The decoded embedded bundle: canonical skill, host map, package trees.
pub struct InstallBundle {
    pub aria_version: String,
    pub aria_bundle_identity: String,
    pub skill_markdown: String,
    skill_markdown_by_host: BTreeMap<String, String>,
    hosts: BTreeMap<String, InstallMapHost>,
    packages: BTreeMap<String, String>,
}
