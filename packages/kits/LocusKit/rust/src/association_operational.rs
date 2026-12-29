//! Association operational value types.
//!
//! Per cookbook §2.4 ("Association operational", empirical-dominant,
//! 6-bit floor).
//!
//! Three axes describe how an association formed and how it ages. They
//! pack into the low 20 bits of `Association::operational_bitmap`:
//!
//! ```text
//! bits 0–11   signal_sources_seen  (bitset — each bit independent)
//! bits 12–17  decay_class          (scale-gapped, raws 0/16/32/48)
//! bits 18–19  arity                (contiguous, raws 0/1)
//! bits 20–63  reserved
//! ```
//!
//! Unlike the contiguous-field axes of `tunnel_operational` /
//! `proposal_operational`, `signal_sources_seen` is a **bitset**: more
//! than one source can be set at once. It is surfaced as the
//! `AssociationSignalSources` newtype read off the masked low 12 bits, not
//! as a named-enum field extract. `decay_class` and `arity` are ordinary
//! fields decoded with `bit_field::extract_field` and a safe fallback to
//! the zero case, matching `tunnel_operational/tunnel_accessors.rs` and the
//! `from_raw` decoders beside it.

mod association_accessors;
mod association_arity;
mod association_arity_raw;
mod association_decay_class;
mod association_decay_class_ord;
mod association_decay_class_partial_ord;
mod association_decay_class_raw;
mod association_signal_sources;
mod association_signal_sources_methods;
#[cfg(test)]
mod tests;

pub use self::association_arity::AssociationArity;
pub use self::association_decay_class::AssociationDecayClass;
pub use self::association_signal_sources::AssociationSignalSources;
