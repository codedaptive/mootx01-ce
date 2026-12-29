//! The inherent impl of `InstallBundle`: decode, select the host payload, list package files.

use std::collections::BTreeMap;

use serde::Deserialize;

use super::{InstallBundle, INSTALL_BUNDLE_JSON};
use crate::core::depth::InstallMapHost;

#[derive(Debug, Deserialize)]
struct InstallMapWire {
    hosts: Vec<InstallMapHost>,
}

#[derive(Debug, Deserialize)]
struct BundleWire {
    #[serde(rename = "ariaVersion")]
    aria_version: Option<String>,
    #[serde(rename = "ariaBundleIdentity")]
    aria_bundle_identity: Option<String>,
    #[serde(rename = "skillMarkdown")]
    skill_markdown: String,
    #[serde(rename = "skillMarkdownByHost")]
    skill_markdown_by_host: Option<BTreeMap<String, String>>,
    #[serde(rename = "installMap")]
    install_map: InstallMapWire,
    /// "<host>/<relpath>" -> file contents.
    packages: BTreeMap<String, String>,
}

impl InstallBundle {
    fn selected_aria_version() -> &'static str {
        // The Rust vertical reads the public selected-surface authority directly.
        // V2 is the unconditional surface; no Cargo feature gate is required.
        aria_mcp::v2::render::V2_SURFACE_VERSION
    }

    fn from_json(json: &str) -> Result<Self, String> {
        let wire: BundleWire = serde_json::from_str(json).map_err(|error| error.to_string())?;
        let aria_version = wire.aria_version.unwrap_or_else(|| "v1".to_string());
        let selected = Self::selected_aria_version();
        if aria_version != selected {
            return Err(format!(
                "install bundle ARIA release {aria_version} does not match executable release {selected}"
            ));
        }
        let aria_bundle_identity = match wire.aria_bundle_identity {
            Some(identity) if !identity.is_empty() => identity,
            _ if aria_version == "v1" => "legacy-v1".to_string(),
            _ => return Err(format!("install bundle has no identity for ARIA release {aria_version}")),
        };
        let mut hosts = BTreeMap::new();
        for h in wire.install_map.hosts {
            hosts.insert(h.id.clone(), h);
        }
        Ok(InstallBundle {
            aria_version,
            aria_bundle_identity,
            skill_markdown: wire.skill_markdown,
            skill_markdown_by_host: wire.skill_markdown_by_host.unwrap_or_default(),
            hosts,
            packages: wire.packages,
        })
    }

    /// Decode the embedded bundle. Panics on malformed embedded data — that is
    /// a build defect (the artifact is committed), surfaced loudly.
    pub fn embedded() -> &'static InstallBundle {
        use std::sync::OnceLock;
        static BUNDLE: OnceLock<InstallBundle> = OnceLock::new();
        BUNDLE.get_or_init(|| {
            Self::from_json(INSTALL_BUNDLE_JSON)
                .expect("embedded install-bundle-v2.json failed to parse (build defect)")
        })
    }

    /// The install-map host for an installer client id, or None when the client
    /// has no skill/plugin payload (claude-desktop, continue, kiro are MCP-only).
    /// Installer client ids and host ids are identical where both exist.
    pub fn host(&self, client_id: &str) -> Option<&InstallMapHost> {
        self.hosts.get(client_id)
    }

    /// Select a generated host wrapper, retaining the neutral scalar for
    /// pre-selector or intentionally shared payloads.
    pub fn skill_markdown_for_host(&self, host_id: &str) -> &str {
        self.skill_markdown_by_host
            .get(host_id)
            .map(String::as_str)
            .unwrap_or(&self.skill_markdown)
    }

    pub fn host_count(&self) -> usize {
        self.hosts.len()
    }

    /// Every host that supports plugin depth (`family == "manifestBundle"`).
    /// Exposed so callers (e.g. `mootx01 upgrade`'s rematerialization pass,
    /// plugin-owned MCP connections) can iterate the plugin-capable hosts without
    /// needing to know every client id up front.
    pub fn plugin_capable_hosts(&self) -> impl Iterator<Item = &InstallMapHost> {
        self.hosts.values().filter(|h| h.supports_plugin())
    }

    /// Package files for a host, keyed by host-relative path.
    pub fn package_files(&self, host_id: &str) -> BTreeMap<String, String> {
        let prefix = format!("{host_id}/");
        self.packages
            .iter()
            .filter_map(|(k, v)| k.strip_prefix(&prefix).map(|rel| (rel.to_string(), v.clone())))
            .collect()
    }
}

#[cfg(test)]
#[path = "methods_tests.rs"]
mod tests;
