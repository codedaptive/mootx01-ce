// Past 150 lines: the bindings and snapshot frame codecs (contract bytes, round trips, every rejection), twenty short tests of one wire format.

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
    // MARK: Frames

    @Test func empty_bindings_encode_to_contract_bytes() throws {
        let encoded = try CorpusIngestAccountingSchema.encodeBindings([])
        #expect(encoded == Self.emptyBindings)
    }

    @Test func one_binding_encodes_to_contract_bytes() throws {
        let encoded = try CorpusIngestAccountingSchema.encodeBindings([binding("v1", [1, 2])])
        #expect(encoded == Self.oneBinding)
    }

    @Test func empty_snapshot_encodes_to_contract_bytes() throws {
        let encoded = try CorpusIngestAccountingSchema.encodeSnapshot(
            CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 2, resources: []))
        #expect(encoded == Self.emptySnapshotEstate1Rev2)
    }

    @Test func one_resource_snapshot_encodes_to_contract_bytes() throws {
        let encoded = try CorpusIngestAccountingSchema.encodeSnapshot(CorpusAccountingSnapshot(
            estateEpoch: 1,
            estateRevision: 2,
            resources: [Self.token("m", epoch: 3, revision: 4, bindings: [binding("v1", [1, 2])])]))
        #expect(encoded == Self.oneResourceSnapshot)
    }

    @Test func bindings_decode_back_to_their_values() throws {
        let decoded = try CorpusIngestAccountingSchema.decodeBindings(Self.oneBinding)
        #expect(decoded == [binding("v1", [1, 2])])
        let empty = try CorpusIngestAccountingSchema.decodeBindings(Self.emptyBindings)
        #expect(empty.isEmpty)
    }

    @Test func snapshot_decodes_back_to_its_value() throws {
        let decoded = try CorpusIngestAccountingSchema.decodeSnapshot(Self.oneResourceSnapshot)
        let expected = CorpusAccountingSnapshot(
            estateEpoch: 1,
            estateRevision: 2,
            resources: [Self.token("m", epoch: 3, revision: 4, bindings: [binding("v1", [1, 2])])])
        #expect(decoded == expected)
    }

    /// Composed U+00E9 and decomposed e + U+0301 are equal as Swift Strings but are
    /// different model identities: the frame and the token compare raw UTF-8 bytes.
    @Test func composed_and_decomposed_model_ids_are_distinct_identities() throws {
        let composed = "caf\u{E9}"
        let decomposed = "cafe\u{301}"
        #expect(composed == decomposed)
        #expect(Array(composed.utf8) != Array(decomposed.utf8))

        let composedToken = Self.token(composed, epoch: 1, revision: 1)
        let decomposedToken = Self.token(decomposed, epoch: 1, revision: 1)
        #expect(composedToken != decomposedToken)

        let composedSnapshot = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 1, resources: [composedToken])
        let decomposedSnapshot = CorpusAccountingSnapshot(estateEpoch: 1, estateRevision: 1, resources: [decomposedToken])
        #expect(composedSnapshot != decomposedSnapshot)
        let composedBytes = try CorpusIngestAccountingSchema.encodeSnapshot(composedSnapshot)
        let decomposedBytes = try CorpusIngestAccountingSchema.encodeSnapshot(decomposedSnapshot)
        #expect(composedBytes != decomposedBytes)
    }

    /// Raw UTF-8 order: the decomposed form (0x65) sorts before the composed form (0xC3).
    @Test func binding_order_is_raw_utf8_order() async throws {
        let composed = Array("caf\u{E9}".utf8)
        let decomposed = Array("cafe\u{301}".utf8)
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeBindings(Self.bindingsFrame([(composed, [1]), (decomposed, [1])]))
        }
        let decoded = try CorpusIngestAccountingSchema.decodeBindings(
            Self.bindingsFrame([(decomposed, [1]), (composed, [1])]))
        #expect(decoded.count == 2)
    }

    @Test func bindings_reject_duplicate_model_versions() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeBindings(Self.bindingsFrame([(Array("v1".utf8), [1]), (Array("v1".utf8), [1])]))
        }
    }

    @Test func bindings_reject_unsorted_model_versions() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeBindings(Self.bindingsFrame([(Array("v2".utf8), [1]), (Array("v1".utf8), [1])]))
        }
    }

    @Test func bindings_reject_invalid_utf8_model_version() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeBindings(Self.bindingsFrame([([0xFF, 0x31], [1])]))
        }
    }

    @Test func bindings_reject_every_truncation_of_a_complete_frame() async {
        for length in 0..<Self.oneBinding.count {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.decodeBindings(Data(Self.oneBinding.prefix(length)))
            }
        }
    }

    @Test func bindings_reject_wrong_magic_unsupported_version_and_trailing_bytes() async {
        var wrongMagic = Array(Self.oneBinding)
        wrongMagic[0] = 0x58
        var wrongVersion = Array(Self.oneBinding)
        wrongVersion[4] = 2
        var trailing = Array(Self.oneBinding)
        trailing.append(0)
        for frame in [wrongMagic, wrongVersion, trailing] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.decodeBindings(Data(frame))
            }
        }
    }

    /// An oversized count is refused before growing the result; an oversized field
    /// length is refused before copying its payload.
    @Test func bindings_reject_counts_and_lengths_beyond_the_buffer_before_allocation() async {
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeBindings(Self.bindingsFrame([], declaredCount: 0xFFFF_FFFF))
        }
        let header: [UInt8] = Array("CIMV".utf8) + [1]
        let hugeLength = Data(header + Self.u32LE(1) + Self.u32LE(0x7FFF_FFFF))
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeBindings(hugeLength)
        }
    }

    @Test func snapshot_rejects_wrong_magic_unsupported_version_and_trailing_bytes() async {
        var wrongMagic = Array(Self.oneResourceSnapshot)
        wrongMagic[0] = 0x58
        var wrongVersion = Array(Self.oneResourceSnapshot)
        wrongVersion[4] = 2
        var trailing = Array(Self.oneResourceSnapshot)
        trailing.append(0)
        for frame in [wrongMagic, wrongVersion, trailing] {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.decodeSnapshot(Data(frame))
            }
        }
    }

    @Test func snapshot_rejects_every_truncation_of_a_complete_frame() async {
        for length in 0..<Self.oneResourceSnapshot.count {
            await expectDecodingFailure {
                try CorpusIngestAccountingSchema.decodeSnapshot(Data(Self.oneResourceSnapshot.prefix(length)))
            }
        }
    }

    @Test func snapshot_rejects_unsorted_and_duplicate_model_ids() async {
        let bindings = Array(Self.emptyBindings)
        let unsorted = Self.snapshotFrame(estateEpoch: 1, estateRevision: 1, resources: [
            Self.resourceEntry(modelID: "n", epoch: 1, revision: 1, bindings: bindings),
            Self.resourceEntry(modelID: "m", epoch: 1, revision: 1, bindings: bindings),
        ])
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeSnapshot(unsorted)
        }
        let duplicate = Self.snapshotFrame(estateEpoch: 1, estateRevision: 1, resources: [
            Self.resourceEntry(modelID: "m", epoch: 1, revision: 1, bindings: bindings),
            Self.resourceEntry(modelID: "m", epoch: 2, revision: 2, bindings: bindings),
        ])
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeSnapshot(duplicate)
        }
    }

    @Test func snapshot_rejects_zero_resource_epoch_or_revision() async {
        let bindings = Array(Self.emptyBindings)
        let zeroEpoch = Self.snapshotFrame(estateEpoch: 1, estateRevision: 1, resources: [
            Self.resourceEntry(modelID: "m", epoch: 0, revision: 4, bindings: bindings),
        ])
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeSnapshot(zeroEpoch)
        }
        let zeroRevision = Self.snapshotFrame(estateEpoch: 1, estateRevision: 1, resources: [
            Self.resourceEntry(modelID: "m", epoch: 3, revision: 0, bindings: bindings),
        ])
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeSnapshot(zeroRevision)
        }
    }

    @Test func snapshot_rejects_a_declared_resource_count_beyond_the_buffer() async {
        let frame = Self.snapshotFrame(estateEpoch: 1, estateRevision: 1, resources: [], declaredCount: 0xFFFF_FFFF)
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeSnapshot(frame)
        }
    }

    /// A nested CIMV must be a complete frame: trailing bytes inside it are refused.
    @Test func snapshot_rejects_nested_bindings_that_are_not_a_complete_frame() async {
        let nested = Array(Self.oneBinding) + [0]
        let frame = Self.snapshotFrame(estateEpoch: 1, estateRevision: 2, resources: [
            Self.resourceEntry(modelID: "m", epoch: 3, revision: 4, bindings: nested),
        ])
        await expectDecodingFailure {
            try CorpusIngestAccountingSchema.decodeSnapshot(frame)
        }
    }
}
