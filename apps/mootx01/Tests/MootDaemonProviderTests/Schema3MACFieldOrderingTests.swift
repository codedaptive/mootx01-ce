import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib
import SubstrateKernel

// MARK: - MAC field ordering and schema-3 round-trip

@Suite("Schema-3 MAC field ordering (MACD-3B1 Part B)")
struct Schema3MACFieldOrderingTests {

    private let root: [UInt8] = [UInt8](repeating: 9, count: 32)

    @Test("schema-3 MAC input is descriptor.macInput() concatenated with 7 wire fields in fixed order")
    func macFieldOrderMatchesSpec() {
        let vector = ProviderVersionVector(
            providerReleaseGeneration: 42,
            managementRevisionMinimum: 11,
            managementRevisionMaximum: 22,
            dataPlaneRevisionMinimum: 33,
            dataPlaneRevisionMaximum: 44,
            estateSchemaMinimum: 55,
            estateSchemaMaximum: 66,
            migrationTargetSchema: nil,
            capabilityRevisions: [:]
        )
        var base3Desc = FirstPartyDescriptor(
            schemaVersion: FirstPartyAuthProtocol.descriptorSchemaVersion,
            providerIdentifier: ServingProfile.mootx01.providerIdentifier,
            serviceIdentifier: ServingProfile.mootx01.serviceIdentifier,
            endpoint: ServingProfile.mootx01.endpoint,
            authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier,
            authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier,
            publishedAt: 1_700_000_000,
            instanceIdentifier: UUID(uuidString: "CCCCCCCC-0000-0000-0000-000000000003")!,
            estateIdentifier: UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!,
            binaryVersion: "1.0.18",
            contractRevision: FirstPartyAuthProtocol.contractRevision,
            mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion,
            capabilities: ["authenticated-first-party", "resident-estate", "tool-surface"].sorted(),
            credentialGeneration: 1,
            descriptorGeneration: 1,
            descriptorMAC: []
        )

        base3Desc.descriptorMAC = ProviderVersionVector.schema3MAC(
            descriptor: base3Desc, vector: vector, installationRoot: root, profile: .mootx01
        )

        var manual = CanonicalEncoder()
        manual.appendBytes(base3Desc.macInput(profile: .mootx01))
        manual.appendUInt64(42)
        manual.appendUInt64(11)
        manual.appendUInt64(22)
        manual.appendUInt64(33)
        manual.appendUInt64(44)
        manual.appendUInt64(55)
        manual.appendUInt64(66)
        let manualMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: root, profile: .mootx01),
            data: manual.bytes
        )

        #expect(base3Desc.descriptorMAC == manualMAC)
    }

    @Test("schema-3 MAC wire field count is exactly 7 scalar UInt64s (56 bytes over macInput)")
    func macWire1FieldsByteLength() {
        var encoder = CanonicalEncoder()
        ProviderVersionVector.current.appendWire1Fields(&encoder)
        #expect(encoder.bytes.count == 7 * 8)
    }

    @Test("schema-3 MAC is longer than schema-2 MAC input by exactly 56 bytes")
    func schema3MACInputLongerThanSchema2ByWireFields() {
        let vector = ProviderVersionVector.current
        let base3Desc = FirstPartyDescriptor(
            schemaVersion: FirstPartyAuthProtocol.descriptorSchemaVersion,
            providerIdentifier: ServingProfile.mootx01.providerIdentifier,
            serviceIdentifier: ServingProfile.mootx01.serviceIdentifier,
            endpoint: ServingProfile.mootx01.endpoint,
            authProtocol: FirstPartyAuthProtocol.authProtocolIdentifier,
            authKeyIdentifier: ServingProfile.mootx01.authKeyIdentifier,
            publishedAt: 1_700_000_000,
            instanceIdentifier: UUID(uuidString: "CCCCCCCC-0000-0000-0000-000000000003")!,
            estateIdentifier: UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!,
            binaryVersion: "1.0.18",
            contractRevision: FirstPartyAuthProtocol.contractRevision,
            mcpProtocolVersion: FirstPartyAuthProtocol.mcpProtocolVersion,
            capabilities: ["authenticated-first-party", "resident-estate", "tool-surface"].sorted(),
            credentialGeneration: 1,
            descriptorGeneration: 1,
            descriptorMAC: []
        )
        let schema2InputLength = base3Desc.macInput(profile: .mootx01).count
        var schema3Encoder = CanonicalEncoder()
        schema3Encoder.appendBytes(base3Desc.macInput(profile: .mootx01))
        vector.appendWire1Fields(&schema3Encoder)
        #expect(schema3Encoder.bytes.count == schema2InputLength + 4 + 56)
    }
}
