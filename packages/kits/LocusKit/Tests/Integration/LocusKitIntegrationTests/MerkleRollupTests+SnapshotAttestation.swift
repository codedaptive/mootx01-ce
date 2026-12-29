// codechi:test zit
// MerkleRollupTests+SnapshotAttestation.swift
// The snapshot attestation tests of MerkleRollupTests.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

extension MerkleRollupTests {

    // MARK: - Part 3: Snapshot attestation

    @Test("createSnapshot writes estate and wing attestations")
    func snapshotContainsAttestations() async throws {
        let (estate, _) = try await makeEstate()
        _ = try await estate.capture(
            captureFrame(content: "snapshot content"), now: Date(timeIntervalSince1970: 1_700_000_000))

        let now = Date(timeIntervalSince1970: 2000)
        let snapshot = try await estate.createSnapshot(label: "test", now: now)

        let attestations = try await SnapshotRegistryOps.attestations(
            rowStore: estate.store.storage.rowStore,
            snapshotId: snapshot.snapshotId)

        #expect(attestations.count >= 2)

        let kinds = Set(attestations.map(\.subjectKind))
        #expect(kinds.contains("estate"))
        #expect(kinds.contains("wing"))
    }

    @Test("snapshot attestation merkle roots are non-empty after capture")
    func snapshotAttestationsNonEmpty() async throws {
        let (estate, _) = try await makeEstate()
        _ = try await estate.capture(
            captureFrame(content: "content for snapshot"), now: Date(timeIntervalSince1970: 1_700_000_000))

        let now = Date(timeIntervalSince1970: 3000)
        let snapshot = try await estate.createSnapshot(label: nil, now: now)

        let attestations = try await SnapshotRegistryOps.attestations(
            rowStore: estate.store.storage.rowStore,
            snapshotId: snapshot.snapshotId)

        for att in attestations {
            #expect(!att.merkleRoot.isEmpty)
            #expect(att.merkleRoot.count == 64)
        }
    }
}
