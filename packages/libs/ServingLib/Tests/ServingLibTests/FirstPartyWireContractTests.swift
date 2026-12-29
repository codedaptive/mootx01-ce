import ServingLib
import ServingLibTestSupport
import SubstrateKernel
import Testing

@Suite("First-party wire map and descriptor authentication contracts")
struct FirstPartyWireContractTests {
    @Test func appendSortedMapEmptyMapBytesAndValueSensitivity() {
        var empty = CanonicalEncoder()
        empty.appendSortedMap([:])
        #expect(empty.bytes == [0, 0, 0, 0])

        var first = CanonicalEncoder()
        first.appendSortedMap(["a": 1])
        var changed = CanonicalEncoder()
        changed.appendSortedMap(["a": 2])
        #expect(first.bytes != changed.bytes)
        #expect(first.bytes.dropLast(8).elementsEqual(changed.bytes.dropLast(8)))
        #expect(Array(first.bytes.suffix(8)) == [0, 0, 0, 0, 0, 0, 0, 1])
        #expect(Array(changed.bytes.suffix(8)) == [0, 0, 0, 0, 0, 0, 0, 2])
    }

    @Test func schemaTwoVerifyMACRefusesSchemaThreeSeal() {
        let root = FirstPartyAuthProtocolTests.fixedRoot
        var schemaTwo = FirstPartyAuthProtocolTests.vectorDescriptor()
        schemaTwo.descriptorMAC = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: root, profile: .mootx01),
            data: schemaTwo.macInput(profile: .mootx01))
        #expect(schemaTwo.verifyMAC(installationRoot: root, profile: .mootx01))

        let vector = ProviderVersionVector(
            providerReleaseGeneration: 1,
            managementRevisionMinimum: 1,
            managementRevisionMaximum: 1,
            dataPlaneRevisionMinimum: 2,
            dataPlaneRevisionMaximum: 2,
            estateSchemaMinimum: 1,
            estateSchemaMaximum: 1,
            migrationTargetSchema: nil,
            capabilityRevisions: [:]
        )
        var schemaThree = FirstPartyAuthProtocolTests.vectorDescriptor()
        schemaThree.schemaVersion = 3
        schemaThree.descriptorMAC = ProviderVersionVector.schema3MAC(
            descriptor: schemaThree, vector: vector, installationRoot: root, profile: .mootx01)
        #expect(ProviderVersionVector.verifySchema3MAC(
            descriptor: schemaThree, vector: vector, installationRoot: root, profile: .mootx01))
        #expect(!schemaThree.verifyMAC(installationRoot: root, profile: .mootx01))
    }
}
