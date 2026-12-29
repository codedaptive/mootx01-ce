// TunnelRetirementTests+OmegaPredicateGuard.swift: the OMEGA predicate guard tests of TunnelRetirementTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension TunnelRetirementTests {

    // MARK: - OMEGA predicate guard (declared tunnels are never retired by OMEGA)

    @Test("declared tunnel has isDreamed = false (OMEGA must skip it)")
    func declaredTunnelIsNotDreamed() async throws {
        let estate = try await makeEstate()
        // Insert a declared tunnel via the estate's capture verb — no provenanceBitmap slot,
        // so provenanceBitmap remains 0, isDreamed = false.
        _ = try await estate.capture(TunnelCaptureFrame(
            sourceWing: "alpha", sourceRoom: "r1",
            targetWing: "beta",  targetRoom: "r2",
            label: "declared-edge", addedBy: "bilby"
        ), now: Date(timeIntervalSince1970: 1_700_000_000))
        let tunnels = try await estate.store.allTunnels()
        #expect(tunnels.count == 1)
        #expect(tunnels.first?.isDreamed == false,
                "capture-path tunnel must have isDreamed = false (declared provenance)")
    }

    @Test("dreamed tunnel has isDreamed = true (OMEGA may retire it)")
    func dreamedTunnelIsDreamed() async throws {
        let estate = try await makeEstate()
        let t = dreamedTunnel(id: "t-dreamed-check")
        try await estate.store.addTunnel(t)

        let fetched = try await estate.store.getTunnel(id: "t-dreamed-check")!
        #expect(fetched.isDreamed == true,
                "dreamed tunnel must have isDreamed = true after provenanceBitmap round-trip")
    }
}
