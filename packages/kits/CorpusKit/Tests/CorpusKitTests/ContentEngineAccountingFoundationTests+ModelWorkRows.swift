import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ContentEngineAccountingFoundationTests {
    // MARK: Model work row validators

    @Test func valid_model_work_row_passes_validation() throws {
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow())
    }

    @Test func model_work_chunk_id_uses_the_same_canonical_uuid_rule() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(
                modelWorkRow(chunkID: "7F0C5A52-3D1B-4C8E-9A61-2B5F0E7D4C10"))
        }
    }

    @Test func model_work_requirements_reject_reserved_bits() async {
        for reserved in [Int64(4), 5] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(requirements: reserved))
            }
        }
    }

    @Test func model_work_representation_needs_a_nonempty_set_of_known_bits() async throws {
        for invalid in [Int64(0), 4] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(representation: invalid))
            }
        }
        for known in [Int64(1), 2, 3] {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(representation: known))
        }
    }

    @Test func model_work_derived_bits_must_be_a_subset_of_representation() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(
                modelWorkRow(representation: 1, derived: 2, derivedSequence: 1))
        }
    }

    @Test func model_work_derived_sequence_is_zero_exactly_when_no_derived_bits() async throws {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(derived: 0, derivedSequence: 1))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(representation: 1, derived: 1, derivedSequence: 0))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(
                admissionSequence: 2, representation: 1, derived: 1, derivedSequence: 3))
        }
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(
            admissionSequence: 2, representation: 1, derived: 1, derivedSequence: 2))
    }

    @Test func model_work_payment_bits_must_be_a_subset_of_requirements() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(requirements: 1, payment: 2))
        }
    }

    /// Paid sequence and revision are zero exactly when counts-applied is unset.
    @Test func model_work_paid_sequence_and_revision_are_zero_exactly_when_counts_unapplied() async throws {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(payment: 0, paidSequence: 2, paymentRevision: 0))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(payment: 1, paidSequence: 0, paymentRevision: 1))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(payment: 1, paidSequence: 2, paymentRevision: 0))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(
                admissionSequence: 2, payment: 1, paidSequence: 3, paymentRevision: 1))
        }
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(
            admissionSequence: 2, payment: 1, paidSequence: 2, paymentRevision: 1))
    }

    /// Evidence from an earlier admission keeps its lower paid and derived sequences.
    @Test func model_work_old_paid_sequence_may_stay_below_admission_after_readmission() throws {
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(
            admissionSequence: 5, representation: 1, derived: 1, derivedSequence: 2,
            payment: 1, paidSequence: 2, paymentRevision: 1))
    }

    @Test func model_work_counts_required_needs_a_nonempty_codec() async throws {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(requirements: 1, codecIdentity: .null))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(requirements: 1, codecIdentity: .blob(Data())))
        }
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(requirements: 1, codecIdentity: .blob(Data([1]))))
    }

    /// A stateless row, one whose requirements do not include counts, may leave its codec NULL.
    @Test func model_work_stateless_row_may_leave_codec_null() throws {
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(requirements: 2, codecIdentity: .null))
    }

    @Test func model_work_positive_basis_generation_needs_a_nonempty_digest() async throws {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(basisGeneration: 1, basisDigest: .null))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(basisGeneration: 1, basisDigest: .text("")))
        }
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(basisGeneration: 1, basisDigest: .text("abc")))
    }

    @Test func model_work_zero_basis_generation_requires_a_null_digest() async throws {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(basisGeneration: 0, basisDigest: .text("abc")))
        }
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(basisGeneration: 0, basisDigest: .null))
    }

    @Test func model_work_counters_reject_negative_values() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(basisGeneration: -1))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(
                admissionSequence: 2, payment: 1, paidSequence: 2, paymentRevision: -1))
        }
    }

    /// The model identity is shared across versions. Each version row validates on
    /// its own; nothing here checks composition ownership.
    @Test func model_work_model_id_is_shared_across_versions_as_metadata_not_owner() async throws {
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(modelVersion: "1.1.0"))
        try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(modelVersion: "1.2.0"))
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateModelWorkRow(modelWorkRow(modelVersion: ""))
        }
    }
}
