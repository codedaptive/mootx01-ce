import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib
import SubstrateKernel


// MARK: - Suite: Schema-3 MAC

@Suite("Schema-3 MAC computation")
struct Schema3MACTests {

    private let root: [UInt8] = [UInt8](repeating: 5, count: 32)
    private let vector = ProviderVersionVector.current

    private func schema2Descriptor() -> FirstPartyDescriptor {
        var d = FirstPartyDescriptor(
            schemaVersion: 2,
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
        d.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: root, profile: .mootx01),
            data: d.macInput(profile: .mootx01)
        )
        return d
    }

    @Test("schema-3 MAC differs from schema-2 MAC for the same descriptor content")
    func schema3MacDiffersFromSchema2() {
        let v2 = schema2Descriptor()
        var schema3Base = FirstPartyDescriptor(
            schemaVersion: FirstPartyAuthProtocol.descriptorSchemaVersion,
            providerIdentifier: v2.providerIdentifier,
            serviceIdentifier: v2.serviceIdentifier,
            endpoint: v2.endpoint,
            authProtocol: v2.authProtocol,
            authKeyIdentifier: v2.authKeyIdentifier,
            publishedAt: v2.publishedAt,
            instanceIdentifier: v2.instanceIdentifier,
            estateIdentifier: v2.estateIdentifier,
            binaryVersion: v2.binaryVersion,
            contractRevision: v2.contractRevision,
            mcpProtocolVersion: v2.mcpProtocolVersion,
            capabilities: v2.capabilities,
            credentialGeneration: v2.credentialGeneration,
            descriptorGeneration: v2.descriptorGeneration,
            descriptorMAC: []
        )
        schema3Base.descriptorMAC = ProviderVersionVector.schema3MAC(
            descriptor: schema3Base, vector: vector, installationRoot: root, profile: .mootx01
        )
        #expect(v2.descriptorMAC != schema3Base.descriptorMAC)
    }

    @Test("schema-3 MAC is exactly 32 bytes (HMAC-SHA256)")
    func macIs32Bytes() {
        let (descriptor, vec) = schema3SealedPair(root: root, vector: vector)
        #expect(descriptor.descriptorMAC.count == FirstPartyAuthProtocol.macByteCount)
        _ = vec
    }

    @Test("schema-3 MAC is deterministic")
    func macDeterministic() {
        let (d1, v1) = schema3SealedPair(root: root, vector: vector)
        let (d2, v2) = schema3SealedPair(root: root, vector: vector)
        #expect(d1.descriptorMAC == d2.descriptorMAC)
        _ = v1; _ = v2
    }

    @Test("changing providerReleaseGeneration changes the schema-3 MAC")
    func releaseGenerationChangesMac() {
        let v1 = vector
        let v2 = ProviderVersionVector(
            providerReleaseGeneration: vector.providerReleaseGeneration + 1,
            managementRevisionMinimum: vector.managementRevisionMinimum,
            managementRevisionMaximum: vector.managementRevisionMaximum,
            dataPlaneRevisionMinimum: vector.dataPlaneRevisionMinimum,
            dataPlaneRevisionMaximum: vector.dataPlaneRevisionMaximum,
            estateSchemaMinimum: vector.estateSchemaMinimum,
            estateSchemaMaximum: vector.estateSchemaMaximum,
            migrationTargetSchema: vector.migrationTargetSchema,
            capabilityRevisions: vector.capabilityRevisions
        )
        let (d1, _) = schema3SealedPair(root: root, vector: v1)
        let (d2, _) = schema3SealedPair(root: root, vector: v2)
        #expect(d1.descriptorMAC != d2.descriptorMAC)
    }

    @Test("changing estateSchemaMaximum changes the schema-3 MAC")
    func estateSchemaMaxChangesMac() {
        let v1 = vector
        let v2 = ProviderVersionVector(
            providerReleaseGeneration: vector.providerReleaseGeneration,
            managementRevisionMinimum: vector.managementRevisionMinimum,
            managementRevisionMaximum: vector.managementRevisionMaximum,
            dataPlaneRevisionMinimum: vector.dataPlaneRevisionMinimum,
            dataPlaneRevisionMaximum: vector.dataPlaneRevisionMaximum,
            estateSchemaMinimum: vector.estateSchemaMinimum,
            estateSchemaMaximum: vector.estateSchemaMaximum + 1,
            migrationTargetSchema: vector.migrationTargetSchema,
            capabilityRevisions: vector.capabilityRevisions
        )
        let (d1, _) = schema3SealedPair(root: root, vector: v1)
        let (d2, _) = schema3SealedPair(root: root, vector: v2)
        #expect(d1.descriptorMAC != d2.descriptorMAC)
    }

}
