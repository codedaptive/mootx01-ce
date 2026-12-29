// Past 150 lines: the accounting validators (counter successor, snapshot token comparison, work-row fields), nineteen short tests that each pass or refuse one stored value.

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
    // MARK: Counter successor

    @Test func checked_successor_advances_zero_to_one() throws {
        let next = try CorpusIngestAccountingSchema.checkedSuccessor(0)
        #expect(next == 1)
    }

    @Test func checked_successor_advances_max_minus_one_to_max() throws {
        let next = try CorpusIngestAccountingSchema.checkedSuccessor(Int64.max - 1)
        #expect(next == Int64.max)
    }

    /// At the top of the range the successor is the maintenance guard, raised before
    /// any mutation. The error is not classified as permanent; the same maximum
    /// still has no successor on a later attempt.
    @Test func checked_successor_at_max_throws_the_maintenance_guard_and_is_not_permanent() async {
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try CorpusIngestAccountingSchema.checkedSuccessor(Int64.max)
        }
        #expect(!CorpusKitError.ingestAccountingMaintenanceRequired.isPermanentRefusal)
    }

    @Test func checked_successor_of_a_negative_value_is_decoding_failure() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.checkedSuccessor(-1)
        }
    }

    // MARK: Snapshot token comparison

    @Test func validate_snapshot_accepts_an_exact_token_match() throws {
        let snapshot = CorpusAccountingSnapshot(
            estateEpoch: 1, estateRevision: 2,
            resources: [Self.token("m", epoch: 3, revision: 4, bindings: [binding("v1", [1, 2])])])
        try CorpusIngestAccountingSchema.validateSnapshot(expected: snapshot, current: snapshot)
    }

    @Test func validate_snapshot_rejects_an_epoch_change_with_the_maintenance_guard() async {
        let expected = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [Self.token("m", epoch: 3, revision: 4)])
        let current = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [Self.token("m", epoch: 5, revision: 4)])
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try CorpusIngestAccountingSchema.validateSnapshot(expected: expected, current: current)
        }
    }

    @Test func validate_snapshot_rejects_a_revision_change_with_the_maintenance_guard() async {
        let expected = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [Self.token("m", epoch: 3, revision: 4)])
        let current = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 3, resources: [Self.token("m", epoch: 3, revision: 4)])
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try CorpusIngestAccountingSchema.validateSnapshot(expected: expected, current: current)
        }
    }

    @Test func validate_snapshot_rejects_a_missing_or_extra_resource_with_the_maintenance_guard() async {
        let one = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [Self.token("m", epoch: 3, revision: 4)])
        let none = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [])
        let two = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [
            Self.token("m", epoch: 3, revision: 4), Self.token("n", epoch: 1, revision: 1),
        ])
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try CorpusIngestAccountingSchema.validateSnapshot(expected: one, current: none)
        }
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try CorpusIngestAccountingSchema.validateSnapshot(expected: one, current: two)
        }
    }

    @Test func validate_snapshot_rejects_a_binding_change_with_the_maintenance_guard() async {
        let expected = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [
            Self.token("m", epoch: 3, revision: 4, bindings: [binding("v1", [1, 2])]),
        ])
        let current = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [
            Self.token("m", epoch: 3, revision: 4, bindings: [binding("v1", [9, 9])]),
        ])
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try CorpusIngestAccountingSchema.validateSnapshot(expected: expected, current: current)
        }
    }

    @Test func validate_snapshot_compares_model_identity_by_raw_utf8() async {
        let expected = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [Self.token("caf\u{E9}", epoch: 3, revision: 4)])
        let current = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: [Self.token("cafe\u{301}", epoch: 3, revision: 4)])
        await expectCorpusError(.ingestAccountingMaintenanceRequired) {
            try CorpusIngestAccountingSchema.validateSnapshot(expected: expected, current: current)
        }
    }

    // MARK: Work row validators

    @Test func valid_work_row_passes_validation() throws {
        try CorpusIngestAccountingSchema.validateWorkRow(workRow())
    }

    @Test func work_row_chunk_id_must_be_a_lowercase_hyphenated_uuid() async {
        let invalid = [
            "7F0C5A52-3D1B-4C8E-9A61-2B5F0E7D4C10",
            "7f0c5a523d1b4c8e9a612b5f0e7d4c10",
            "7f0c5a52-3d1b-4c8e-9a61-2b5f0e7d4c1",
            "",
        ]
        for chunkID in invalid {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateWorkRow(workRow(chunkID: chunkID))
            }
        }
    }

    @Test func work_row_source_id_must_be_nonempty() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateWorkRow(workRow(sourceID: ""))
        }
    }

    /// The stamp is the existing 16-byte HLC wire form, read through `HLC(wireBytes:)`.
    @Test func work_row_stamp_must_be_the_sixteen_byte_hlc_wire_form() async throws {
        let stamp = HLC(physicalTime: 1_750_000_000_000, logicalCount: 3, nodeID: 7)
        try CorpusIngestAccountingSchema.validateWorkRow(workRow(stamp: Data(stamp.wireBytes)))
        for length in [15, 17] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateWorkRow(
                    workRow(stamp: Data(repeating: 0, count: length)))
            }
        }
    }

    @Test func work_row_admission_epoch_and_sequence_must_be_positive() async {
        for (epoch, sequence) in [(Int64(0), Int64(2)), (1, 0), (-1, 2)] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateWorkRow(
                    workRow(admissionEpoch: epoch, admissionSequence: sequence))
            }
        }
    }

    @Test func work_row_requirements_reject_reserved_bits_and_accept_known_bits() async throws {
        for reserved in [Int64(4), 6] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateWorkRow(workRow(requirements: reserved))
            }
        }
        for known in [Int64(1), 2, 3] {
            try CorpusIngestAccountingSchema.validateWorkRow(workRow(requirements: known))
        }
    }

    @Test func work_row_lifecycle_accepts_exactly_one_state_bit() async throws {
        for held in [Int64(1), 2] {
            try CorpusIngestAccountingSchema.validateWorkRow(workRow(lifecycle: held))
        }
        for invalid in [Int64(0), 3, 4, 8] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateWorkRow(workRow(lifecycle: invalid))
            }
        }
    }

    /// Keyword epoch and sequence are both zero (unpaid) or both positive, with the
    /// sequence at or below the admission sequence.
    @Test func work_row_keyword_pair_is_both_unpaid_or_both_positive_within_admission() async throws {
        let admission: Int64 = 5
        for (epoch, sequence) in [(Int64(0), Int64(5)), (2, 0), (2, 6), (-1, 0)] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.validateWorkRow(workRow(
                    admissionSequence: admission, keywordEpoch: epoch, keywordSequence: sequence))
            }
        }
        for (epoch, sequence) in [(Int64(0), Int64(0)), (2, 5), (3, 1)] {
            try CorpusIngestAccountingSchema.validateWorkRow(workRow(
                admissionSequence: admission, keywordEpoch: epoch, keywordSequence: sequence))
        }
    }

    @Test func work_row_write_instant_accepts_timestamp_and_iso8601_text_only() async throws {
        try CorpusIngestAccountingSchema.validateWorkRow(workRow(writeInstant: .timestamp(Self.fixedNow)))
        try CorpusIngestAccountingSchema.validateWorkRow(workRow(writeInstant: .text("2026-11-03T10:00:00.000Z")))
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateWorkRow(workRow(writeInstant: .text("not a date")))
        }
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.validateWorkRow(workRow(writeInstant: .int(5)))
        }
    }
}
