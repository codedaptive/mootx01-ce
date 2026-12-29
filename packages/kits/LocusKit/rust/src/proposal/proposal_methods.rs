use super::Proposal;
use crate::adjectives::State;
use crate::estate_types::LatticeAnchor;

// Substrate math is not reimplemented here. SimHash, Hamming distance,
// OR-reduce, Fingerprint256 ops, HammingNN top-K, HLC tick, MatrixDecay, the
// audit-log fold, Bradley-Terry, NMF, FFT, eigenvalue centrality and every
// other substrate primitive live in substrate-types, substrate-kernel or
// substrate-ml, and are conformance-gated. The write gate, `audit_gate::admit`,
// lives in substrate-lib (`substrate_lib::audit_gate`). See
// docs/engineering/HARNESS_REFERENCE.md and
// packages/libs/Substrate{Types,Kernel,ML,Lib}/AGENTS.md.
use substrate_kernel::bit_field;

impl Proposal {
    /// Construct a proposal with all-zero bitmaps, the safe baseline.
    pub fn new(
        id: String,
        target_row_id: String,
        lattice_anchor: LatticeAnchor,
        filed_at: i64,
    ) -> Self {
        Proposal {
            id,
            target_row_id,
            justification: None,
            candidate_state: 0,
            lattice_anchor,
            adjective_bitmap: 0,
            operational_bitmap: 0,
            provenance_bitmap: 0,
            filed_at,
        }
    }

    /// Decode bits 0–5 of `adjective_bitmap` as a `State` (6-bit field,
    /// cookbook §2.3 — shared with `Drawer`). Returns `State::Rejected`
    /// for undeclared raw values, matching `State::from_raw`: the row is
    /// outside the believed set, so a proposal with an undeclared state is
    /// never read as pending or accepted. `state` is the axis a proposal moves
    /// through over its lifecycle — `Pending` while it awaits
    /// confirmation, then `Accepted`, `Rejected`, or `Withdrawn`.
    pub fn state(&self) -> State {
        // Cookbook §2.3: state at bits 0–5.
        State::from_raw(bit_field::extract_field(self.adjective_bitmap, 0, 6))
    }

    /// Decode bits 6–11 of `adjective_bitmap` as an `AdjectiveSensitivity`.
    /// Returns `AdjectiveSensitivity::Secret` for undeclared raw values,
    /// matching `AdjectiveSensitivity::from_raw` (fail closed to the most
    /// restricted tier).
    ///
    /// A proposal inherits its target drawer's sensitivity tier at creation
    /// (§D.2): the `propose` path stamps these bits from `target_drawer.
    /// adjective_sensitivity()`. Cookbook §2.3 6-bit field.
    pub fn adjective_sensitivity(&self) -> crate::adjectives::AdjectiveSensitivity {
        // Cookbook §2.3: adjective sensitivity at bits 6–11 of adjective_bitmap.
        crate::adjectives::AdjectiveSensitivity::from_raw(
            bit_field::extract_field(self.adjective_bitmap, 6, 6),
        )
    }
}
