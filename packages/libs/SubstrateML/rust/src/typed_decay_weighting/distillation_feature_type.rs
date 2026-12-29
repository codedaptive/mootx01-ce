// typed_decay_weighting/distillation_feature_type.rs
//
// `DistillationFeatureType`: Feature type classification for distillation scoring.

/// Feature type classification for distillation scoring.
///
/// String representations are fixed: conformance compares them byte-for-byte.
///
/// Decay rates mirror diffusion noise schedules: high-frequency features
/// (numerical, e.g. version numbers) become stale quickly; low-frequency
/// features (entities, e.g. domain concepts) persist across major changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistillationFeatureType {
    /// Entity features (domain concepts, named things). λ = 0.1 — slowest decay.
    Entity,
    /// Relation features (connections between entities). λ = 0.2.
    Relation,
    /// Temporal features (time-anchored facts). λ = 0.5.
    Temporal,
    /// Numerical features (counts, versions, measurements). λ = 0.8 — fastest decay.
    Numerical,
}
