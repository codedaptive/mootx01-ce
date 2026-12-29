use super::{
    ProposalConfidenceBucket, ProposalConfirmationSource, ProposalGeneratedByClass, ProposalKind,
    ProposalTargetObjectType,
};
use crate::proposal::Proposal;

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
    /// Decode bits 0–5 of `operational_bitmap` as a `ProposalKind`.
    pub fn proposal_kind(&self) -> ProposalKind {
        ProposalKind::from_raw(bit_field::extract_field(self.operational_bitmap, 0, 6))
    }

    /// Decode bits 6–11 of `operational_bitmap` as a
    /// `ProposalTargetObjectType`.
    pub fn target_object_type(&self) -> ProposalTargetObjectType {
        ProposalTargetObjectType::from_raw(bit_field::extract_field(self.operational_bitmap, 6, 6))
    }

    /// Decode bits 12–17 of `operational_bitmap` as a
    /// `ProposalConfirmationSource`.
    pub fn confirmation_source(&self) -> ProposalConfirmationSource {
        ProposalConfirmationSource::from_raw(bit_field::extract_field(
            self.operational_bitmap,
            12,
            6,
        ))
    }

    /// Decode bits 18–23 of `operational_bitmap` as a
    /// `ProposalGeneratedByClass`.
    pub fn generated_by_class(&self) -> ProposalGeneratedByClass {
        ProposalGeneratedByClass::from_raw(bit_field::extract_field(self.operational_bitmap, 18, 6))
    }

    /// Decode bits 24–29 of `operational_bitmap` as a
    /// `ProposalConfidenceBucket`. Returns `Null` for the
    /// intentionally-gapped scale sentinels.
    pub fn confidence_bucket(&self) -> ProposalConfidenceBucket {
        ProposalConfidenceBucket::from_raw(bit_field::extract_field(self.operational_bitmap, 24, 6))
    }
}
