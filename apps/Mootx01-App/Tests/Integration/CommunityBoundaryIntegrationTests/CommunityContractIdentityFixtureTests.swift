// These cases read apps/mootx01/Contracts/community-1.1 from disk (another zone's files),
// so they are repo integration tests (rit_).
import AriaMCPWire
import ServingLib
import Foundation
@testable import MootCommunityGateway
import Testing

@Suite("Community contract identity against the frozen community-1.1 bundle")
struct CommunityContractIdentityFixtureTests {
    @Test("compiled Community contract identity matches the frozen bundle")
    func rit_compiledContractIdentityMatchesFrozenBundle() throws {
        let contractRoot = repositoryRoot()
            .appendingPathComponent("apps/mootx01/Contracts/community-1.1", isDirectory: true)
        let contractData = try Data(contentsOf: contractRoot.appendingPathComponent("contract.json"))
        let contract = try #require(
            JSONSerialization.jsonObject(with: contractData) as? [String: Any]
        )
        let digest = try String(
            contentsOf: contractRoot.appendingPathComponent("fixture-bundle.sha256"),
            encoding: .utf8
        ).trimmingCharacters(in: .whitespacesAndNewlines)
        let endpoints = try #require(contract["endpoints"] as? [[String: Any]])

        #expect(contract["contractID"] as? String == CommunityContractIdentity.contractID)
        #expect(contract["contractVersion"] as? String == CommunityContractIdentity.contractVersion)
        #expect(contract["fixtureDigestAlgorithm"] as? String == CommunityContractIdentity.fixtureDigestAlgorithm)
        #expect(digest == CommunityContractIdentity.fixtureDigest)
        #expect(endpoints.contains { $0["name"] as? String == CommunityContractIdentity.method })
    }

    @Test("authenticated daemon accepts the exact frozen identity fixture")
    func rit_exactCommunityContractIdentityIsAccepted() async throws {
        let descriptor = try #require(CommunityDaemonDescriptorFile.decode(try descriptorData()))
        let response = try identityFixture(caseID: "identity-exact-match", digest: CommunityContractIdentity.fixtureDigest)
        let caller = ContractIdentityCaller(structured: response, estateID: Self.estateID)

        let verdict = await CommunityContractIdentity.verify(caller: caller, descriptor: descriptor)

        #expect(verdict == .accepted)
    }

    @Test("contract mismatch and widened identity both fail closed")
    func rit_incompatibleOrWidenedCommunityContractIdentityIsRefused() async throws {
        let descriptor = try #require(CommunityDaemonDescriptorFile.decode(try descriptorData()))
        let mismatch = try identityFixture(caseID: "identity-digest-mismatch")
        let mismatchCaller = ContractIdentityCaller(structured: mismatch, estateID: Self.estateID)
        #expect(await CommunityContractIdentity.verify(
            caller: mismatchCaller,
            descriptor: descriptor
        ) == .incompatible)

        var widenedObject = try #require(
            identityFixture(
                caseID: "identity-exact-match",
                digest: CommunityContractIdentity.fixtureDigest
            ).objectValue
        )
        widenedObject["estatePath"] = .string("/forbidden/estate.sqlite")
        let widenedCaller = ContractIdentityCaller(
            structured: .object(widenedObject),
            estateID: Self.estateID
        )
        #expect(await CommunityContractIdentity.verify(
            caller: widenedCaller,
            descriptor: descriptor
        ) == .failed)
    }

    private static let instanceID = UUID(uuidString: "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA")!
    private static let estateID = UUID(uuidString: "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB")!

    private func descriptorData() throws -> Data {
        try JSONSerialization.data(withJSONObject: descriptorObject(), options: [.sortedKeys])
    }

    private func repositoryRoot() -> URL {
        var root = URL(fileURLWithPath: #filePath)
        for _ in 0..<6 { root.deleteLastPathComponent() }
        return root
    }

    private func identityFixture(caseID: String, digest: String? = nil) throws -> JSONValue {
        let fixtureURL = repositoryRoot()
            .appendingPathComponent("apps/mootx01/Contracts/community-1.1/fixtures/identity.json")
        let fixture = try #require(
            JSONSerialization.jsonObject(with: Data(contentsOf: fixtureURL)) as? [String: Any]
        )
        let cases = try #require(fixture["cases"] as? [[String: Any]])
        let selected = try #require(cases.first { $0["id"] as? String == caseID })
        var result = try #require(selected["result"] as? [String: Any])
        if let digest { result["fixtureDigest"] = digest }
        result["daemonInstanceID"] = Self.instanceID.uuidString
        result["estateID"] = Self.estateID.uuidString
        return try JSONValue.from(result)
    }

    private func descriptorObject() throws -> [String: Any] {
        [
            "schemaVersion": DaemonContract.schemaVersion,
            "providerIdentifier": DaemonContract.providerIdentifier,
            "serviceIdentifier": DaemonContract.serviceIdentifier,
            "endpoint": DaemonContract.firstPartyEndpoint,
            "authProtocol": DaemonContract.authProtocol,
            "authKeyIdentifier": DaemonContract.authKeyIdentifier,
            "publishedAt": 1_766_000_000,
            "instanceIdentifier": Self.instanceID.uuidString,
            "estateIdentifier": Self.estateID.uuidString,
            "binaryVersion": "1.1.0",
            "contractRevision": DaemonContract.supportedContractRevision,
            "mcpProtocolVersion": DaemonContract.mcpProtocolVersion,
            "capabilities": DaemonCapability.allCases.map(\.rawValue).sorted(),
            "credentialGeneration": "7",
            "descriptorGeneration": "11",
            "descriptorMAC": FirstPartyAuthProtocol.base64URLEncode(
                [UInt8](repeating: 0xA5, count: FirstPartyAuthProtocol.macByteCount)
            ),
            "providerReleaseGeneration": "1",
            "managementRevisionMinimum": 1,
            "managementRevisionMaximum": 1,
            "dataPlaneRevisionMinimum": 2,
            "dataPlaneRevisionMaximum": 2,
            "estateSchemaMinimum": 1,
            "estateSchemaMaximum": 1,
        ]
    }
}
