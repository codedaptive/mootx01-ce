// NodeMotionEstateTests.swift
//
// The row-id contract of the diffusion node lens's estate entry points,
// NodeMotionLens.run(kit:handle:rowID:now:lambdaPerDay:) and
// NodeMotionLens.anomaly(kit:handle:rowID:now:lambdaPerDay:churnThreshold:).
// Both delegate to the internal audit-source overloads
// run(rowID:now:lambdaPerDay:auditEntries:) and
// anomaly(rowID:now:lambdaPerDay:churnThreshold:auditEntries:). The latter
// delegates the row-id parse to run; these tests drive the overloads with a fake
// audit source and no estate.
//
// Contract under test (neuron-determinism S1):
//   - A rowID that is not a UUID string is rejected with
//     MOOTx01Error.invalidRowID(rowID:). It is never replaced by a random
//     UUID: that would report a verdict for a row id the caller did not ask
//     about.
//   - A valid UUID string, in either letter case, yields a NodeMotion whose
//     rowID is the parsed UUID.

import Testing
import Foundation
@testable import NeuronKit

@Suite("NodeMotionLens estate entry points — row-id and clock contract")
struct NodeMotionEstateTests {

    /// Fixed caller clock. The fold must use this value, not a wall-clock read.
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    /// A drawer id in the form GLK mints it: `UUID().uuidString`, uppercase.
    private let drawerID = "6F9619FF-8B86-D011-B42D-00C04FC964FF"

    // MARK: - run: non-UUID rowID

    @Test("run rejects a non-UUID rowID with invalidRowID, not a random UUID")
    func runRejectsNonUUIDRowID() async throws {
        await #expect(throws: MOOTx01Error.invalidRowID(rowID: "not-a-uuid")) {
            _ = try await NodeMotionLens.run(rowID: "not-a-uuid", now: now) { _ in [] }
        }
    }

    // MARK: - anomaly: non-UUID rowID propagates from run

    @Test("anomaly propagates invalidRowID for a non-UUID rowID")
    func anomalyPropagatesInvalidRowID() async throws {
        await #expect(throws: MOOTx01Error.invalidRowID(rowID: "not-a-uuid")) {
            _ = try await NodeMotionLens.anomaly(rowID: "not-a-uuid", now: now) { _ in [] }
        }
    }

    // MARK: - run: valid UUID strings keep their parsed identity

    // Drawer ids are minted with UUID().uuidString (uppercase). The lowercase
    // vector checks that the parser accepts the other letter case and that the
    // returned rowID is the same UUID, not a re-minted one.
    @Test("run keeps the parsed rowID for a lowercase UUID string")
    func runKeepsRowIDLowercase() async throws {
        try await withSharedIntellectusLock {
            let expected = try #require(UUID(uuidString: drawerID))
            let motion = try await NodeMotionLens.run(
                rowID: drawerID.lowercased(), now: now) { _ in [] }
            #expect(motion.rowID == expected)
        }
    }

    @Test("run keeps the parsed rowID for an uppercase UUID string")
    func runKeepsRowIDUppercase() async throws {
        try await withSharedIntellectusLock {
            let expected = try #require(UUID(uuidString: drawerID))
            let motion = try await NodeMotionLens.run(
                rowID: drawerID.uppercased(), now: now) { _ in [] }
            #expect(motion.rowID == expected)
        }
    }
}
