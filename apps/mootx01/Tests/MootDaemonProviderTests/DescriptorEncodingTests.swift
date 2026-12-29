import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// MARK: - Descriptor publication
//
// Shared helpers: DescriptorPublisherSupport.swift.

@Suite("Descriptor encoding")
struct DescriptorEncodingTests {

    @Test("encode/decode round-trips the full schema-3 record")
    func roundTrip() {
        let vector = ProviderVersionVector.current
        let descriptor = sealedDescriptor(vector: vector)
        let decoded = DescriptorPublisher.decode(DescriptorPublisher.encode(descriptor, vector: vector))
        #expect(decoded?.descriptor == descriptor)
        #expect(decoded?.vector == vector)
    }

    @Test("the encoding is deterministic")
    func deterministic() {
        let vector = ProviderVersionVector.current
        let descriptor = sealedDescriptor(vector: vector)
        #expect(
            DescriptorPublisher.encode(descriptor, vector: vector) ==
            DescriptorPublisher.encode(descriptor, vector: vector)
        )
    }

    @Test("the encoded record carries exactly the twenty-three schema-3 fields and no secret")
    func fieldSetExact() throws {
        let vector = ProviderVersionVector.current
        let data = DescriptorPublisher.encode(sealedDescriptor(vector: vector), vector: vector)
        let object = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let keys = Set((object ?? [:]).keys)
        #expect(keys == [
            // Schema-2 fields (16)
            "schemaVersion", "providerIdentifier", "serviceIdentifier", "endpoint",
            "authProtocol", "authKeyIdentifier", "publishedAt", "instanceIdentifier",
            "estateIdentifier", "binaryVersion", "contractRevision", "mcpProtocolVersion",
            "capabilities", "credentialGeneration", "descriptorGeneration", "descriptorMAC",
            // Schema-3 additions (7)
            "providerReleaseGeneration",
            "managementRevisionMinimum", "managementRevisionMaximum",
            "dataPlaneRevisionMinimum", "dataPlaneRevisionMaximum",
            "estateSchemaMinimum", "estateSchemaMaximum",
        ])
        // No path-shaped or root-shaped content anywhere in the serialization.
        let text = String(decoding: data, as: UTF8.self)
        #expect(!text.contains("/Users/"))
        #expect(!text.contains("/Library/"))
        #expect(!text.contains("sqlite"))
    }

    @Test("generations are decimal strings on the wire, exact at UInt64.max")
    func generationsAreStrings() throws {
        let vector = ProviderVersionVector.current
        let descriptor = sealedDescriptor(
            credentialGeneration: UInt64.max,
            descriptorGeneration: UInt64.max - 1,
            vector: vector
        )
        let data = DescriptorPublisher.encode(descriptor, vector: vector)
        let object = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        #expect(object?["credentialGeneration"] as? String == "18446744073709551615")
        #expect(object?["descriptorGeneration"] as? String == "18446744073709551614")
        let decoded = DescriptorPublisher.decode(data)
        #expect(decoded?.descriptor.credentialGeneration == UInt64.max)
    }

    @Test("providerReleaseGeneration is a decimal string on the wire")
    func releaseGenerationIsString() throws {
        let vector = ProviderVersionVector.current
        let data = DescriptorPublisher.encode(sealedDescriptor(vector: vector), vector: vector)
        let object = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        let raw = object?["providerReleaseGeneration"] as? String
        #expect(raw != nil)
        #expect(raw == "1")
    }

    @Test("malformed records decode as nil")
    func malformedNil() {
        #expect(DescriptorPublisher.decode(Data("garbage".utf8)) == nil)
        #expect(DescriptorPublisher.decode(Data("{}".utf8)) == nil)
        #expect(DescriptorPublisher.decode(Data()) == nil)
    }

    @Test("a schema-2 record decodes as nil — exact-set check rejects 16-key records")
    func schema2DecodesAsNilFailClosed() {
        // A schema-2 descriptor has 16 keys; the schema-3 decoder requires exactly
        // 23.  The exact-set check fails, returning nil — correct fail-closed
        // behaviour.  The legacy classification is provided separately by
        // ProviderVersionVector.isLegacyDescriptor (covered in LegacyClassificationTests).
        let schema2Object: [String: Any] = [
            "schemaVersion": 2, "providerIdentifier": "com.mootx01.mgr",
            "serviceIdentifier": "com.mootx01.daemon",
            "endpoint": "http://127.0.0.1:4242/mcp/first-party",
            "authProtocol": "hmac-sha256-hkdf-v1", "authKeyIdentifier": "installation-root-v1",
            "publishedAt": NSNumber(value: 1_700_000_000 as UInt64),
            "instanceIdentifier": "CCCCCCCC-0000-0000-0000-000000000003",
            "estateIdentifier": "AAAAAAAA-0000-0000-0000-000000000001",
            "binaryVersion": "1.0.0", "contractRevision": 2, "mcpProtocolVersion": "2025-11-25",
            "capabilities": ["authenticated-first-party"], "credentialGeneration": "1",
            "descriptorGeneration": "1", "descriptorMAC": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA==",
        ]
        let data = (try? JSONSerialization.data(withJSONObject: schema2Object, options: [.sortedKeys])) ?? Data()
        #expect(DescriptorPublisher.decode(data) == nil)
    }

    @Test("a tampered published record fails MAC verification")
    func tamperFailsMAC() {
        let root = [UInt8](repeating: 5, count: 32)
        let vector = ProviderVersionVector.current
        var descriptor = sealedDescriptor(root: root, vector: vector)
        let expected = ProviderVersionVector.schema3MAC(
            descriptor: descriptor, vector: vector, installationRoot: root, profile: .mootx01
        )
        #expect(descriptor.descriptorMAC == expected)
        descriptor.binaryVersion = "9.9.9"
        let tampered = ProviderVersionVector.schema3MAC(
            descriptor: descriptor, vector: vector, installationRoot: root, profile: .mootx01
        )
        #expect(descriptor.descriptorMAC != tampered)
    }
}
