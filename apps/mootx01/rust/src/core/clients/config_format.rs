//! `ConfigFormat`, a client config file's format.

/// Config file format — drives the merge path (§4.2: never write one format
/// into another's file) and the wired-detection check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigFormat {
    Json,
    Toml,
    Yaml,
}
