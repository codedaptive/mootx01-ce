//! `InstallDepthArg`: the `install --mode` integration depth.

/// §4.4 `--mode` value: integration depth. Parse-layer mirror of
/// core::depth::InstallDepth (kept here so the cli module stays pure and
/// dependency-light; install.rs maps it to the core type).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallDepthArg {
    Server,
    Skills,
    Plugin,
}
