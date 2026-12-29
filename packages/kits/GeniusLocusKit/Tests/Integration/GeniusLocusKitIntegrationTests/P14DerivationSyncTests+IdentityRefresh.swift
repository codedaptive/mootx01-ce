import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import FactExtractionKit
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

// P14DerivationSyncTests: a producer's identity refresh reaches a peer that holds the row, with the
// producer's observer on time and slow. The shared flow is in P14DerivationSyncTestsSupport+Flows.swift.

extension P14DerivationSyncTests {
    @Test("a producer's identity refresh reaches a peer that holds the row: the new result is accepted and the peer refreshes its own copy in place")
    func identityRefreshReachesAPeerHoldingTheRow() async throws {
        try await identityRefreshFlow(delayedObserver: false)
    }

    @Test("a producer's identity refresh reaches a peer that holds the row when the producer's observer is slow")
    func identityRefreshHoldsWhenTheProducersObserverIsSlow() async throws {
        try await identityRefreshFlow(delayedObserver: true)
    }
}
