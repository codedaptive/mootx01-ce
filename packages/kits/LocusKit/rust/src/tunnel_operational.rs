//! Tunnel operational value types.
//!
//! Per `docs/specs/GENIUSLOCUS_ARCHITECTURE_SPEC_v0.35.md` Appendix A
//! and § 5.6.
//!
//! Five typed axes describe a tunnel's relationship semantics and
//! operational state. `TunnelKind` is the relationship vocabulary
//! (10 cases) stored in a dedicated `kind_id` column. The remaining
//! four axes — `TunnelDirection`, `TunnelLifecycle`, `TunnelOriginClass`,
//! `TunnelStrength` — pack into the per-row `operational_bitmap` Int64
//! column.
//!
//! ## Tunnel operational layout (low-to-high)
//!
//! ```text
//! bits 0–2   TunnelDirection    (3 bits, contiguous, 4 cases)
//! bits 3–5   TunnelLifecycle    (3 bits, contiguous, 4 cases)
//! bits 6–8   TunnelOriginClass  (3 bits, contiguous, 5 cases)
//! bits 9–11  TunnelStrength     (3 bits, scale-gapped, raws 0/2/4/6)
//! bit  12    has_inverse        (1 bit, exclusive)
//! bit  13    is_retired         (1 bit, set when OMEGA retires an
//!            unreinforced dreamed tunnel; cleared when a later
//!            co-recall re-forms it)
//! bit  14    is_endorsed        (1 bit, review ladder — a model
//!            reviewer endorsed this still-Proposed tunnel; NOT a
//!            lifecycle case, only the user activates)
//! bit  15    is_contested       (1 bit, review ladder — the ext
//!            ledger holds both a model endorsement and a model
//!            objection)
//! bits 16–63 reserved
//! ```
//!
//! ## Tunnel provenance layout (low-to-high)
//!
//! ```text
//! bit  0     is_dreamed         (1 bit, set when the dreaming pipeline
//!                                forms the tunnel)
//! bits 1–63  reserved
//! ```
//!
//! Pattern mirrors `drawer_operational/drawer_operational_accessors.rs`: named-enum accessors decode
//! each axis from a single i64 column with a safe fallback when an
//! unrecognised raw value appears. The fallback is the zero case for
//! direction, origin class and strength (including the intentional
//! scale-gap sentinels — raws 1, 3, 5, 7 for strength). Lifecycle is the
//! exception: raws 4–7 fall back to `Withdrawn`, not `Active` (LOCUSKIT_SPEC § B-8c).

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical Swift and
// Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. The write gate, `audit_gate::admit`,
// lives in substrate-lib (`substrate_lib::audit_gate`).
// See packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────

mod tunnel_accessors;
mod tunnel_direction;
mod tunnel_direction_raw;
mod tunnel_kind;
mod tunnel_kind_all;
mod tunnel_kind_raw;
mod tunnel_lifecycle;
mod tunnel_lifecycle_raw;
mod tunnel_origin_class;
mod tunnel_origin_class_raw;
mod tunnel_provenance_accessors;
mod tunnel_strength;
mod tunnel_strength_ord;
mod tunnel_strength_partial_ord;
mod tunnel_strength_raw;
#[cfg(test)]
mod tests;

pub use self::tunnel_direction::TunnelDirection;
pub use self::tunnel_kind::TunnelKind;
pub use self::tunnel_lifecycle::TunnelLifecycle;
pub use self::tunnel_origin_class::TunnelOriginClass;
pub use self::tunnel_strength::TunnelStrength;
