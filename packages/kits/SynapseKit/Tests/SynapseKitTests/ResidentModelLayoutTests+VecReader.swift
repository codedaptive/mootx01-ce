// ResidentModelLayoutTests+VecReader.swift
//
// ResidentModelLayoutTests: the .vec reader rejects a format 0x0003 sidecar and a partition index that
// is not the keys' run table. The suite: ResidentModelLayoutTests.swift; its helpers:
// ResidentModelLayoutTests+Fixtures.swift.

import Testing
import EngramLib
import Foundation
@testable import SynapseKit

extension ResidentModelLayoutTests {
    // MARK: - The .vec reader

    /// A sidecar written at format 0x0003 (the interleaved layout, one span
    /// per model) is stale under 0x0004 even when everything else about it is
    /// well formed: the version field alone rejects it, `load` starts empty,
    /// and the store above rebuilds it from the table on open. Nothing reads
    /// an old sidecar's partition index.
    @Test func format0x0003SidecarIsRejectedSoTheStoreRebuildsIt() async throws {
        let path = scratchURL("vec-0003", "vec")
        let store = ResidentArrayStore(sidecarURL: path)
        try await store.append(key: keyOf("item-a", "model-a"), bytes: engramBytes(1))
        try await store.append(key: keyOf("item-b", "model-a"), bytes: engramBytes(2))

        // The version field is the two bytes after the 4-byte magic.
        var old = try Data(contentsOf: path)
        let versionRange = kVecMagic.count..<(kVecMagic.count + 2)
        var current = Data()
        current.appendLE16(kVecVersion)
        #expect(Data(old[versionRange]) == current, "the file carries the current version")
        var earlier = Data()
        earlier.appendLE16(0x0003)
        old.replaceSubrange(versionRange, with: earlier)
        #expect(failsToDecode { _ = try ResidentArrayStore.parseSidecar(old) },
                "an earlier format version is a decoding failure")

        try old.write(to: path)
        let reopened = ResidentArrayStore(sidecarURL: path)
        try await reopened.load()
        #expect(await reopened.snapshot().count == 0, "the stale file leaves the store empty")
        #expect(await reopened.currentGenerationStamp().isEmpty)
    }

    /// The partition index must be the model run table of the keys: a scan
    /// trusts it to name each model's slots, so a well-formed sidecar whose
    /// table disagrees with its keys is refused rather than scanned.
    @Test func parseRejectsAPartitionIndexThatIsNotTheKeysRunTable() throws {
        let ka = keyOf("item-1", "model-a")
        let kb = keyOf("item-1", "model-b")
        let ka2 = keyOf("item-2", "model-a")
        // Keys interleave models (a, b, a): their true run table is three runs.
        let keys = [ka, kb, ka2]
        let truth = ResidentVectorArray.buildPartitions(keys: keys)
        #expect(truth.count == 3)

        func make(_ partitions: [ModelPartitionEntry]) -> ResidentVectorArray {
            ResidentVectorArray(
                kind: .binary, stride: 32, count: 3,
                storage: Data(count: 96), keys: keys,
                modelPartitions: partitions, tombstones: [0])
        }
        let path = scratchURL("vec-index", "vec")

        // The truth round-trips.
        try ResidentArrayStore.writeSidecar(make(truth), generations: [:], to: path)
        _ = try ResidentArrayStore.readSidecar(from: path)

        // The 0x0003 shape: one first-to-last span per model, interleaved.
        let spans = [
            ModelPartitionEntry(modelID: "model-a", range: 0..<3),
            ModelPartitionEntry(modelID: "model-b", range: 1..<2),
        ]
        try ResidentArrayStore.writeSidecar(make(spans), generations: [:], to: path)
        #expect(failsToDecode { _ = try ResidentArrayStore.readSidecar(from: path) },
                "a span table is not a run table")

        // Runs that do not tile [0, count).
        let gap = [
            ModelPartitionEntry(modelID: "model-a", range: 0..<1),
            ModelPartitionEntry(modelID: "model-b", range: 2..<3),
        ]
        try ResidentArrayStore.writeSidecar(make(gap), generations: [:], to: path)
        #expect(failsToDecode { _ = try ResidentArrayStore.readSidecar(from: path) },
                "runs with a hole are refused")
    }
}
