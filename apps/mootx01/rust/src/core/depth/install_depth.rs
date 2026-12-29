//! `InstallDepth`, the requested integration depth; its impl lives in `core/depth/install_depth/`.

mod methods;

/// Requested integration depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallDepth {
    Server,
    Skills,
    Plugin,
}
