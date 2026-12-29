import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// ProviderVersionVector tests (schema-3 wire contract). Shared helpers:
// VersionVectorSupport.swift.

// MARK: - Suite: Missing schema-3 field — fail-closed decode

@Suite("Missing schema-3 vector field — fail-closed decode")
struct MissingVectorFieldDecodeTests {

    /// Build a valid 23-field schema-3 JSON, then remove one field and confirm
    /// that DescriptorPublisher.decode() returns nil (exact-set check fails).
    private func dataDropping(_ key: String) -> Data {
        let (desc, vec) = schema3SealedPair()
        let full = DescriptorPublisher.encode(desc, vector: vec)
        guard var object = try? JSONSerialization.jsonObject(with: full) as? [String: Any] else {
            return Data()
        }
        object.removeValue(forKey: key)
        return (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data()
    }

    @Test("missing providerReleaseGeneration decodes as nil")
    func missingProviderReleaseGeneration() {
        #expect(DescriptorPublisher.decode(dataDropping("providerReleaseGeneration")) == nil)
    }

    @Test("missing managementRevisionMinimum decodes as nil")
    func missingManagementRevisionMinimum() {
        #expect(DescriptorPublisher.decode(dataDropping("managementRevisionMinimum")) == nil)
    }

    @Test("missing managementRevisionMaximum decodes as nil")
    func missingManagementRevisionMaximum() {
        #expect(DescriptorPublisher.decode(dataDropping("managementRevisionMaximum")) == nil)
    }

    @Test("missing dataPlaneRevisionMinimum decodes as nil")
    func missingDataPlaneRevisionMinimum() {
        #expect(DescriptorPublisher.decode(dataDropping("dataPlaneRevisionMinimum")) == nil)
    }

    @Test("missing dataPlaneRevisionMaximum decodes as nil")
    func missingDataPlaneRevisionMaximum() {
        #expect(DescriptorPublisher.decode(dataDropping("dataPlaneRevisionMaximum")) == nil)
    }

    @Test("missing estateSchemaMinimum decodes as nil")
    func missingEstateSchemaMinimum() {
        #expect(DescriptorPublisher.decode(dataDropping("estateSchemaMinimum")) == nil)
    }

    @Test("missing estateSchemaMaximum decodes as nil")
    func missingEstateSchemaMaximum() {
        #expect(DescriptorPublisher.decode(dataDropping("estateSchemaMaximum")) == nil)
    }

    @Test("missing a schema-2 field also decodes as nil")
    func missingSchemaVersionDecodeNil() {
        #expect(DescriptorPublisher.decode(dataDropping("schemaVersion")) == nil)
    }

    @Test("an extra field (24 keys) decodes as nil — exact-set check rejects it")
    func extraFieldDecodeNil() {
        let (desc, vec) = schema3SealedPair()
        let full = DescriptorPublisher.encode(desc, vector: vec)
        guard var object = try? JSONSerialization.jsonObject(with: full) as? [String: Any] else {
            return
        }
        object["unexpectedNewField"] = "injected"  // 24th key
        let data = (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data()
        // The exact-set check against 23 fieldNames must reject a 24-key record.
        #expect(DescriptorPublisher.decode(data) == nil)
    }
}
