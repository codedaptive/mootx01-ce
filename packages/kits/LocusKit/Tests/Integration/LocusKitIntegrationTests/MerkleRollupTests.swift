// codechi:test zit
// MerkleRollupTests.swift
//
// Tests for the Merkle content-integrity rollup.
// Covers: room-level root, wing/estate cascade, full recompute,
// snapshot attestation, on-demand leaf hashing, direct rollup cascade
// (bypassing capture verb), and graceful early-return on missing room node.
// The tests are in the MerkleRollupTests+<Part>.swift files beside this one.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import SubstrateLib
import SubstrateTypes
@testable import LocusKit

@Suite("Merkle rollup — room → wing → estate (NT-L3)", .scratchDirectory)
struct MerkleRollupTests {

    let testOwner = OwnerCredentials(ownerIdentifier: "test-owner")

    // MARK: - Helpers

    func makeEstate() async throws -> (Estate, URL) {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(
            storage: storage, owner: testOwner, now: TestInstant.now)
        return (estate, url)
    }

    func captureFrame(
        content: String,
        room: String = "Lab",
        wing: String = "Science"
    ) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("001"),
            addedBy: "test",
            embeddingModelID: "test-model",
            wing: wing
        )
    }

}
