import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// ProviderVersionVector tests (schema-3 wire contract). Shared helpers:
// VersionVectorSupport.swift.

// MARK: - Suite: ProviderVersionVector construction

@Suite("ProviderVersionVector construction")
struct VersionVectorConstructionTests {

    @Test("current vector carries the module's compile-time constants")
    func currentVectorConstants() {
        let v = ProviderVersionVector.current
        #expect(v.providerReleaseGeneration == 1)
        #expect(v.managementRevisionMinimum == 1)
        #expect(v.managementRevisionMaximum == 1)
        #expect(v.dataPlaneRevisionMinimum == 2)
        #expect(v.dataPlaneRevisionMaximum == 2)
        #expect(v.estateSchemaMinimum == 1)
        #expect(v.estateSchemaMaximum == 1)
        #expect(v.migrationTargetSchema == nil)
        #expect(v.capabilityRevisions.isEmpty)
    }

}
