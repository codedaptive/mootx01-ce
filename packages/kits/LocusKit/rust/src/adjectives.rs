//! Adjective bitmap axis enums.
//!
//! This module holds the four backing axis enums. They are leaves. The `Drawer`
//! accessors that decode them live on the Drawer type in `drawer_operational/drawer_state_accessors.rs`,
//! `drawer_operational/drawer_operational_accessors.rs` and `drawer/drawer_adjective_bits.rs`.
//! The adjective-axis accessors are `state()`
//! (bits 0–5), `adjective_sensitivity()` (bits 6–11), `exportability()` (bits 12–17),
//! `trust()` (bits 18–23), the cluster predicates `is_currently_believed()`,
//! `is_knew_past()` and `is_terminal()`, the obligation flags
//! `dreaming_recalc_required()` (bit 26), and `sealed()` (bit 27).
//!
//! ## Adjective bitmap layout (per cookbook §2.3 / §2.8)
//!
//! Six-bit fields per cookbook v0.6 and invariant I-15. The raw values are
//! scale-gapped so that the cluster predicate is a single shift-mask:
//! `cluster(state) = (state >> 4) & 0x3`.
//!
//! ```text
//! bits 0–5   State                  (gradient, 10 cases per §2.3 / §2.8)
//! bits 6–11  AdjectiveSensitivity   (scale-gapped, raw 0/16/32/48)
//! bits 12–17 AdjectiveExportability (scale-gapped, raw 0/32)
//! bits 18–23 Trust                  (gradient, 7 cases at raw 0–6)
//! bit  24    State-extension flag   (cookbook §2.9 issue C2)
//! bit  25    Lineage-clustering flag
//! bit  26    Dreaming-recalc-required flag (obligation)
//! bit  27    Sealed flag            (custody trust hint; 1 = sealed)
//! bits 28–63 reserved
//! ```
//!
//! Each decoder is a named enum that extracts one axis from a single `i64` column.
//! For `State`, `Trust` and `AdjectiveSensitivity`, an undeclared raw value fails
//! closed. It does not fall back to the zero case: the decoder maps it to a fixed
//! case chosen for its axis (`State::Rejected`, `Trust::Ambient`,
//! `AdjectiveSensitivity::Secret`). The typed decoders therefore never read a row
//! whose state, trust or sensitivity is unknown as currently believed, trusted or
//! normal. The state and sensitivity recall filters in `bitmap_evaluator.rs` read
//! the same way: a cluster filter admits only the declared raws of its cluster, so
//! an undeclared state raw in 4–15 matches no cluster and is not currently believed
//! (LOCUSKIT_SPEC § B-8c).
//! `AdjectiveExportability` keeps its `Private` fallback: non-exportable is the
//! safe direction for that axis. Declared raws decode to themselves.

mod adjective_exportability;
mod adjective_exportability_raw;
mod adjective_sensitivity;
mod adjective_sensitivity_raw;
mod state;
mod state_raw;
mod trust;
mod trust_raw;
#[cfg(test)]
mod tests;

pub use self::adjective_exportability::AdjectiveExportability;
pub use self::adjective_sensitivity::AdjectiveSensitivity;
pub use self::state::State;
pub use self::trust::Trust;
