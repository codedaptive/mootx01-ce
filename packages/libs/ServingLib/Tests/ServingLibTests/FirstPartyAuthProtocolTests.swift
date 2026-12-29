import Testing
import Foundation
import ServingLib
import ServingLibTestSupport

@Suite("First-party auth protocol — constants, canonical bytes and derivation")
struct FirstPartyAuthProtocolTests {

    static let fixedRoot: [UInt8] = (0..<32).map { UInt8($0) }

    static let instanceUUID = UUID(uuidString: "3F2504E0-4F89-11D3-9A0C-0305E82C3301")!
    static let estateUUID = UUID(uuidString: "0A5B9C3D-7E21-4F6A-8B4C-1D2E3F4A5B6C")!

    static func vectorDescriptor(mac: [UInt8] = []) -> FirstPartyDescriptor {
        FirstPartyDescriptor(
            schemaVersion: 2,
            providerIdentifier: "com.mootx01.mgr",
            serviceIdentifier: "com.mootx01.daemon",
            endpoint: "http://127.0.0.1:4242/mcp/first-party",
            authProtocol: "hmac-sha256-hkdf-v1",
            authKeyIdentifier: "installation-root-v1",
            publishedAt: 1_766_000_000,
            instanceIdentifier: instanceUUID,
            estateIdentifier: estateUUID,
            binaryVersion: "1.1.0",
            contractRevision: 2,
            mcpProtocolVersion: "2025-11-25",
            capabilities: ["authenticated-first-party", "resident-estate", "tool-surface"],
            credentialGeneration: 1,
            descriptorGeneration: 1,
            descriptorMAC: mac
        )
    }

    @Test("Protocol constants are exactly the contracted spellings")
    func constantsAreExact() {
        #expect(FirstPartyAuthProtocol.authProtocolIdentifier == "hmac-sha256-hkdf-v1")
        #expect(FirstPartyAuthProtocol.descriptorSchemaVersion == 3)
        #expect(FirstPartyAuthProtocol.contractRevision == 2)
        #expect(FirstPartyAuthProtocol.mcpProtocolVersion == "2025-11-25")
        #expect(FirstPartyAuthProtocol.contentType == "application/json")
        #expect(FirstPartyAuthProtocol.maxChallenges == 128)
        #expect(FirstPartyAuthProtocol.maxSessions == 64)
        #expect(FirstPartyAuthProtocol.replayWindowWidth == 128)
        #expect(FirstPartyAuthProtocol.challengeLifetime == 30)
        #expect(FirstPartyAuthProtocol.sessionIdleTimeout == 900)
        #expect(FirstPartyAuthProtocol.sessionAbsoluteTimeout == 28_800)
    }

    @Test func profileHeaderLookupNames() {
        #expect(ServingProfile.mootx01.sequenceHeader == "mootx01-sequence")
        #expect(ServingProfile.mootx01.requestMACHeader == "mootx01-request-mac")
        #expect(ServingProfile.mootx01.responseMACHeader == "mootx01-response-mac")
    }

    @Test func versionCompatibilityVerdictWireStrings() {
        let rows: [(verdict: VersionCompatibilityVerdict, wire: String)] = [
            (.compatible, "compatible"),
            (.generationDowngrade, "generationDowngrade"),
            (.keepOwnerNoOverlap, "keepOwnerNoOverlap"),
            (.candidateCannotReadEstate, "candidateCannotReadEstate"),
            (.legacyNotEligibleForAutomatedTakeover, "legacyNotEligibleForAutomatedTakeover"),
            (.updateApp, "updateApp"),
            (.updateCliService, "updateCliService"),
            (.updateCliClient, "updateCliClient"),
            (.repairOwnership, "repairOwnership")
        ]
        #expect(VersionCompatibilityVerdict.allCases == rows.map(\.verdict))
        for row in rows {
            #expect(row.verdict.rawValue == row.wire, "\(row.wire)")
            #expect(VersionCompatibilityVerdict(rawValue: row.wire) == row.verdict, "\(row.wire)")
        }
        #expect(VersionCompatibilityVerdict(rawValue: "Compatible") == nil)
    }

    static func sampleTranscript() -> [UInt8] {
        let descriptor = vectorDescriptor(mac: [UInt8](repeating: 0x11, count: 32))
        return FirstPartyAuthProtocol.sessionTranscript(
            descriptorDigest: descriptor.digest(profile: .mootx01),
            providerIdentifier: descriptor.providerIdentifier,
            serviceIdentifier: descriptor.serviceIdentifier,
            endpoint: descriptor.endpoint,
            instanceIdentifier: descriptor.instanceIdentifier,
            estateIdentifier: descriptor.estateIdentifier,
            binaryVersion: descriptor.binaryVersion,
            descriptorSchemaVersion: descriptor.schemaVersion,
            contractRevision: descriptor.contractRevision,
            mcpProtocolVersion: descriptor.mcpProtocolVersion,
            credentialGeneration: descriptor.credentialGeneration,
            descriptorGeneration: descriptor.descriptorGeneration,
            clientNonce: [UInt8](repeating: 0xC1, count: 32),
            serverNonce: [UInt8](repeating: 0x53, count: 32),
            sessionIdentifier: [UInt8](repeating: 0x07, count: 16),
            issuedAt: 1_766_000_100,
            idleExpiry: 1_766_000_100 + 900,
            absoluteExpiry: 1_766_000_100 + 28_800,
            profile: .mootx01
        )
    }
}
