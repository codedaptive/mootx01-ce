import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib

// ProviderVersionVector tests (schema-3 wire contract). Shared helpers:
// VersionVectorSupport.swift.

// MARK: - Suite: Legacy detection

/// A schema-2 descriptor encoded with the 16-field format, for legacy-detection tests.
private func legacySchema2Data() -> Data {
    // Construct a minimal valid-looking 16-field JSON with literal schemaVersion: 2.
    // The exact field values don't matter for legacy classification — only the key set.
    let object: [String: Any] = [
        "schemaVersion": 2,
        "providerIdentifier": "com.mootx01.mgr",
        "serviceIdentifier": "com.mootx01.daemon",
        "endpoint": "http://127.0.0.1:4242/mcp/first-party",
        "authProtocol": "hmac-sha256-hkdf-v1",
        "authKeyIdentifier": "installation-root-v1",
        "publishedAt": NSNumber(value: 1_700_000_000 as UInt64),
        "instanceIdentifier": "CCCCCCCC-0000-0000-0000-000000000003",
        "estateIdentifier": "AAAAAAAA-0000-0000-0000-000000000001",
        "binaryVersion": "1.0.0",
        "contractRevision": 2,
        "mcpProtocolVersion": "2025-11-25",
        "capabilities": ["authenticated-first-party"],
        "credentialGeneration": "1",
        "descriptorGeneration": "1",
        "descriptorMAC": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
    ]
    return (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data()
}

/// A schema-3 descriptor encoded with the 23-field format.
private func schema3Data(
    instance: UUID = UUID(uuidString: "CCCCCCCC-0000-0000-0000-000000000003")!,
    estate: UUID = UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!,
    vector: ProviderVersionVector = .current
) -> Data {
    let d = schema3SealedPair(instance: instance, estate: estate, vector: vector)
    return DescriptorPublisher.encode(d.descriptor, vector: d.vector)
}

@Suite("Legacy descriptor classification")
struct LegacyClassificationTests {

    @Test("schema-2 encoded data is classified as legacy")
    func schema2IsLegacy() {
        let data = legacySchema2Data()
        #expect(ProviderVersionVector.isLegacyDescriptor(data))
    }

    @Test("schema-3 encoded data is NOT classified as legacy")
    func schema3IsNotLegacy() {
        let data = schema3Data()
        #expect(!ProviderVersionVector.isLegacyDescriptor(data))
    }

    @Test("garbage data is not classified as legacy")
    func garbageNotLegacy() {
        #expect(!ProviderVersionVector.isLegacyDescriptor(Data("garbage".utf8)))
        #expect(!ProviderVersionVector.isLegacyDescriptor(Data()))
        #expect(!ProviderVersionVector.isLegacyDescriptor(Data("{}".utf8)))
    }

    @Test("extra fields disqualify the legacy classification")
    func extraFieldNotLegacy() {
        let object: [String: Any] = [
            "schemaVersion": 2, "providerIdentifier": "x", "serviceIdentifier": "x",
            "endpoint": "x", "authProtocol": "x", "authKeyIdentifier": "x",
            "publishedAt": 0, "instanceIdentifier": "x", "estateIdentifier": "x",
            "binaryVersion": "x", "contractRevision": 0, "mcpProtocolVersion": "x",
            "capabilities": [], "credentialGeneration": "0", "descriptorGeneration": "0",
            "descriptorMAC": "x",
            "extra": "field",  // 17th field — must not match the 16-field schema-2 set
        ]
        let data = (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data()
        #expect(!ProviderVersionVector.isLegacyDescriptor(data))
    }

    @Test("missing fields disqualify the legacy classification")
    func missingFieldNotLegacy() {
        let object: [String: Any] = [
            "schemaVersion": 2, "providerIdentifier": "x", "serviceIdentifier": "x",
            "endpoint": "x", "authProtocol": "x", "authKeyIdentifier": "x",
            "publishedAt": 0, "instanceIdentifier": "x", "estateIdentifier": "x",
            "binaryVersion": "x", "contractRevision": 0, "mcpProtocolVersion": "x",
            "capabilities": [], "credentialGeneration": "0", "descriptorGeneration": "0",
            // descriptorMAC missing — 15 fields only
        ]
        let data = (try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])) ?? Data()
        #expect(!ProviderVersionVector.isLegacyDescriptor(data))
    }
}
