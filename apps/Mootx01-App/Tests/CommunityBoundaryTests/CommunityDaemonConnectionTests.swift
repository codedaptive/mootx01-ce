// Kept over 150 lines: one suite's tests of the Community daemon-only connection and its descriptor; test files here are split only past 300 lines.
import AriaMCPWire
import ServingLib
import Foundation
@testable import MootCommunityGateway
import Testing

@Suite("Community daemon-only connection")
struct CommunityDaemonConnectionTests {
    @Test("schema-3 descriptor wire format decodes without exposing estate storage")
    func descriptorDecodes() throws {
        let descriptor = CommunityDaemonDescriptorFile.decode(try descriptorData())

        #expect(descriptor?.schemaVersion == DaemonContract.schemaVersion)
        #expect(descriptor?.estateIdentifier == Self.estateID)
        #expect(descriptor?.credentialGeneration == 7)
        #expect(descriptor?.descriptorGeneration == 11)
        #expect(descriptor?.descriptorMAC == [UInt8](repeating: 0xA5, count: 32))
        #expect(descriptor?.capabilities == Set(DaemonCapability.allCases))
    }

    @Test("schema-3 decoder accepts the resident EE capability vocabulary")
    func residentEECapabilitiesDecode() throws {
        var object = try descriptorObject()
        object["capabilities"] = [
            "authenticated-first-party",
            "federation-sync",
            "product-dock",
            "resident-estate",
            "tool-surface",
        ]

        let descriptor = CommunityDaemonDescriptorFile.decode(
            try JSONSerialization.data(withJSONObject: object, options: [.sortedKeys])
        )

        #expect(descriptor?.capabilities == [
            .authenticatedFirstParty,
            .federationSync,
            .productDock,
            .residentEstate,
            .toolSurface,
        ])
    }

    @Test("descriptor reader rejects widened and non-canonical records")
    func malformedDescriptorsFailClosed() throws {
        var extra = try descriptorObject()
        extra["estatePath"] = "/private/estate.sqlite"
        #expect(CommunityDaemonDescriptorFile.decode(try JSONSerialization.data(withJSONObject: extra)) == nil)

        var leadingZero = try descriptorObject()
        leadingZero["descriptorGeneration"] = "011"
        #expect(CommunityDaemonDescriptorFile.decode(
            try JSONSerialization.data(withJSONObject: leadingZero)
        ) == nil)

        var unknownCapability = try descriptorObject()
        unknownCapability["capabilities"] = ["authenticated-first-party", "unknown"]
        #expect(CommunityDaemonDescriptorFile.decode(
            try JSONSerialization.data(withJSONObject: unknownCapability)
        ) == nil)
    }

    @Test("missing descriptor is unavailable and oversized descriptor is refused")
    func descriptorFileOutcomes() throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }

        let missing = directory.appendingPathComponent("missing.json")
        #expect(try CommunityDaemonDescriptorFile.load(from: missing) == nil)

        let oversized = directory.appendingPathComponent("oversized.json")
        try Data(repeating: 0x20, count: 65 * 1024).write(to: oversized)
        #expect(throws: CommunityDaemonDescriptorFile.ReadError.oversized) {
            try CommunityDaemonDescriptorFile.load(from: oversized)
        }
    }

    // This suite ships to Community, so it reads only files Community ships:
    // EE-only paths (App/Mootx01App.swift, apps/mootx01/Sources/MootProductDock/,
    // the EE project.yml's other targets) do not exist there and are not read here.

    @Test("Community release entitlement uses the daemon custody App Group")
    func communityReleaseUsesTeamPrefixedCustodyGroup() throws {
        let appRoot = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
        let entitlementsURL = appRoot
            .appendingPathComponent("CommunityApp/Mootx01-Community-macOS.entitlements")
        let plist = try #require(
            PropertyListSerialization.propertyList(
                from: Data(contentsOf: entitlementsURL),
                format: nil
            ) as? [String: Any]
        )
        let groups = try #require(
            plist["com.apple.security.application-groups"] as? [String]
        )

        let projectURL = try #require(
            ["project.community.yml", "project.yml"]
                .map { appRoot.appendingPathComponent($0) }
                .first { FileManager.default.fileExists(atPath: $0.path) }
        )
        let project = try String(contentsOf: projectURL, encoding: .utf8)
        let targetStart = try #require(project.range(of: "  Mootx01-Community-macOS:"))
        let targetEnd = try #require(
            project.range(
                of: "  Mootx01-Community-UITestHost:",
                range: targetStart.upperBound..<project.endIndex
            )
        )
        let generatedTarget = String(project[targetStart.lowerBound..<targetEnd.lowerBound])

        #expect(groups == ["G94X5T5GK7.group.com.codedaptive.mootx01"])
        #expect(generatedTarget.contains(
            "com.apple.security.application-groups:\n"
                + "          - G94X5T5GK7.group.com.codedaptive.mootx01"
        ))
        #expect(!generatedTarget.contains(
            "com.apple.security.application-groups:\n"
                + "          - group.com.codedaptive.mootx01"
        ))
    }

    private static let instanceID = UUID(uuidString: "AAAAAAAA-AAAA-4AAA-8AAA-AAAAAAAAAAAA")!
    private static let estateID = UUID(uuidString: "BBBBBBBB-BBBB-4BBB-8BBB-BBBBBBBBBBBB")!

    private func descriptorData() throws -> Data {
        try JSONSerialization.data(withJSONObject: descriptorObject(), options: [.sortedKeys])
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
