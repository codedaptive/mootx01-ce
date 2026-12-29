import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider
import ServingLib


// MARK: - Suite: Schema-3 MAC verification

@Suite("Schema-3 MAC verification — verifySchema3MAC")
struct Schema3MACVerificationTests {

    private let fixedRoot: [UInt8] = Array(repeating: 0xAB, count: 32)

    @Test("verifySchema3MAC returns true for a freshly sealed schema-3 descriptor")
    func verifySchema3MACPassesForValidDescriptor() {
        var (desc, vec) = schema3SealedPair()
        desc.descriptorMAC = ProviderVersionVector.schema3MAC(
            descriptor: desc, vector: vec, installationRoot: fixedRoot, profile: .mootx01
        )
        #expect(ProviderVersionVector.verifySchema3MAC(
            descriptor: desc, vector: vec, installationRoot: fixedRoot, profile: .mootx01
        ))
    }

    @Test("verifySchema3MAC returns false when the MAC is corrupted")
    func verifySchema3MACFailsForCorruptedMAC() {
        var (desc, vec) = schema3SealedPair()
        desc.descriptorMAC = ProviderVersionVector.schema3MAC(
            descriptor: desc, vector: vec, installationRoot: fixedRoot, profile: .mootx01
        )
        desc.descriptorMAC[0] ^= 0xFF
        #expect(!ProviderVersionVector.verifySchema3MAC(
            descriptor: desc, vector: vec, installationRoot: fixedRoot, profile: .mootx01
        ))
    }

    @Test("verifySchema3MAC returns false when a vector field is altered after sealing")
    func verifySchema3MACFailsWhenVectorFieldAltered() {
        var (desc, vec) = schema3SealedPair()
        desc.descriptorMAC = ProviderVersionVector.schema3MAC(
            descriptor: desc, vector: vec, installationRoot: fixedRoot, profile: .mootx01
        )
        let tamperedVec = ProviderVersionVector(
            providerReleaseGeneration: vec.providerReleaseGeneration + 1,
            managementRevisionMinimum: vec.managementRevisionMinimum,
            managementRevisionMaximum: vec.managementRevisionMaximum,
            dataPlaneRevisionMinimum: vec.dataPlaneRevisionMinimum,
            dataPlaneRevisionMaximum: vec.dataPlaneRevisionMaximum,
            estateSchemaMinimum: vec.estateSchemaMinimum,
            estateSchemaMaximum: vec.estateSchemaMaximum,
            migrationTargetSchema: vec.migrationTargetSchema,
            capabilityRevisions: vec.capabilityRevisions
        )
        #expect(!ProviderVersionVector.verifySchema3MAC(
            descriptor: desc, vector: tamperedVec, installationRoot: fixedRoot, profile: .mootx01
        ))
    }

    @Test("verifySchema3MAC returns false when the MAC has wrong byte count")
    func verifySchema3MACFailsForWrongMACLength() {
        var (desc, vec) = schema3SealedPair()
        desc.descriptorMAC = Array(repeating: 0x00, count: FirstPartyAuthProtocol.macByteCount - 1)
        #expect(!ProviderVersionVector.verifySchema3MAC(
            descriptor: desc, vector: vec, installationRoot: fixedRoot, profile: .mootx01
        ))
    }
}
