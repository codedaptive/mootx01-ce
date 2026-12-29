import Foundation
import ServingLib

enum FirstPartyVectorFixture {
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
}
