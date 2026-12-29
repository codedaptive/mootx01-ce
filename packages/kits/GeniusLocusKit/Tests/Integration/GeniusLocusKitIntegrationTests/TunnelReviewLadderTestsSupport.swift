import Testing
import Foundation
import LocusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateML
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// Shared setup for the TunnelReviewLadderTests suite: the review instant and the typed-proof filer.

extension TunnelReviewLadderTests {
    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    /// File the typed proof pair (validity-overlap Employer facts).
    func proveTyped(
        _ subject: String, _ a: Drawer, _ b: Drawer,
        kit: GeniusLocusKit, handle: EstateHandle
    ) async throws {
        _ = try await kit.captureKGFact(
            handle, subject: subject, predicate: "Employer",
            object: "Acme Robotics", sourceDrawerID: a.id, now: Self.t0)
        _ = try await kit.captureKGFact(
            handle, subject: subject, predicate: "Employer",
            object: "Beta Corp", sourceDrawerID: b.id, now: Self.t0)
    }
}
