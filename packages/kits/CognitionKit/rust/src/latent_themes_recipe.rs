//! LatentThemes: the "what you're actually about" recipe (Lens 2, Topics).
//! Recalls a set of drawers, builds the co-occurrence of their metadata
//! field-values, and factors it (NeuronKit `latent_themes`, which factors with
//! GLK `MatrixNMF`) into soft latent themes. These are the emergent topics in how
//! the estate is filed, with mixed membership.
//!
//! Layer discipline: the recipe SEQUENCES. It recalls via GLK and factors via
//! NeuronKit. Read-only. It has no capability gate, since this is a structural
//! read plus a reasoning surface, not a declared NeuronKitCapability function.
//!
//! Co-occurrence model: within each recalled drawer, its field-value labels
//! (`room:`, `kind:`, `channel:`, `sensitivity:`) all co-occur. The matrix tier
//! accumulates the same co-occurrence from the audit log. This recipe builds it
//! from the recalled set so it stays a pure sequence over the GLK recall verb.

mod run_latent_themes;

pub use run_latent_themes::run_latent_themes;

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
