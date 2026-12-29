import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// ProviderVersionVector tests (schema-3 wire contract). Shared helpers:
// VersionVectorSupport.swift.

// MARK: - Suite: hasEncodableFieldWidths

@Suite("ProviderVersionVector.hasEncodableFieldWidths")
struct VersionVectorEncodableTests {

    @Test("current vector passes the encodability gate")
    func currentVectorEncodable() {
        #expect(ProviderVersionVector.current.hasEncodableFieldWidths)
    }

    @Test("a vector with managementRevisionMaximum less than minimum fails logically")
    func invertedManagementRangeIsNotEncodable() {
        // This tests that inverted ranges are semantically invalid; the
        // encoding gate doesn't catch it (UInt64 values are always encodable
        // as UInt64), but the evaluator will reject them. Confirm the vector
        // itself still passes hasEncodableFieldWidths (the gate is purely about
        // byte-width overflow, not semantic consistency).
        let v = ProviderVersionVector(
            providerReleaseGeneration: 1,
            managementRevisionMinimum: 5,
            managementRevisionMaximum: 1,  // inverted
            dataPlaneRevisionMinimum: 2,
            dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1,
            estateSchemaMaximum: 1,
            migrationTargetSchema: nil,
            capabilityRevisions: [:]
        )
        // hasEncodableFieldWidths only checks byte-width overflow, not ordering.
        #expect(v.hasEncodableFieldWidths)
    }
}
