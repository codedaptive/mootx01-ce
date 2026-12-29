//! `Stress`: the stress process.

/// The stress process, killed when the bench ends by any path.
pub(super) struct Stress(pub(super) std::process::Child);
