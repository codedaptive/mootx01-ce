// RebuildDerivedAcceleratorsParityTests+Admission.swift
// RebuildDerivedAcceleratorsParityTests: stale handles and draining or quiesced estates at entry (suite declared in RebuildDerivedAcceleratorsParityTests.swift).

import Testing
import Foundation
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
@testable import SynapseKit

extension RebuildDerivedAcceleratorsParityTests {
    /// Asserts that `.estateQuiesced` is thrown and that its payload names `handle`.
    private func expectQuiesced(from handle: EstateHandle, body: () async throws -> Void) async {
        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await body()
        }
        if case .estateQuiesced(let uuid)? = thrown {
            #expect(uuid == handle.estateUUID, "estateQuiesced UUID mismatch")
        } else {
            Issue.record("expected .estateQuiesced(\(handle.estateUUID)), got \(String(describing: thrown))")
        }
    }

    // MARK: - Stale handle

    /// Regression guard: a closed handle is no longer in the registry and must keep
    /// raising `estateNotOpen` with its own UUID.
    @Test("Stale handle raises estateNotOpen")
    func staleHandleRaisesEstateNotOpen() async throws {
        let (kit, handle, _) = try await openKit()
        try await kit.close(handle)

        let thrown = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
        }
        if case .estateNotOpen(let uuid)? = thrown {
            #expect(uuid == handle.estateUUID, "estateNotOpen UUID mismatch")
        } else {
            Issue.record("expected .estateNotOpen(\(handle.estateUUID)), got \(String(describing: thrown))")
        }
    }

    // MARK: - Draining and quiesced at entry

    /// `drain` sets `.draining` and then `.quiesced` with no suspension in between,
    /// so a caller cannot observe `.draining` by calling `drain`. This test sets the
    /// state through `forceMountState` instead. `close` does hold `.draining` across
    /// a suspension, and the mid-refresh tests below reach that state through `close`.
    @Test("Draining estate raises estateQuiesced")
    func drainingEstateRaisesEstateQuiesced() async throws {
        let (kit, handle, _) = try await openKit()
        await kit.forceMountState(.draining, for: handle)

        await expectQuiesced(from: handle) {
            try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
        }
    }

    /// `quiesce` is the public path to `.quiesced`, as in `QuiescedVerbGateTests`.
    @Test("Quiesced estate raises estateQuiesced")
    func quiescedEstateRaisesEstateQuiesced() async throws {
        let (kit, handle, _) = try await openKit()
        try await kit.quiesce(handle)

        await expectQuiesced(from: handle) {
            try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
        }
    }
}
