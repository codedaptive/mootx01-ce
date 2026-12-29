// FixedFirstPartyRootProvider.swift
import AriaMCPWire
import ServingLib

/// A fixed in-memory root, for tests inside AriaMCP and the DEBUG-only test
/// entry. It holds key material in process memory, which is precisely what the
/// data-protection Keychain exists to avoid.
struct FixedFirstPartyRootProvider: FirstPartyRootProviding {
    private let root: [UInt8]
    let credentialGeneration: UInt64

    init(root: [UInt8], credentialGeneration: UInt64 = 1) {
        self.root = root
        self.credentialGeneration = credentialGeneration
    }

    func installationRoot() async throws -> [UInt8] {
        guard root.count == FirstPartyAuthProtocol.rootKeyByteCount else {
            throw FirstPartyAuthError.rootMalformed
        }
        return root
    }
}
