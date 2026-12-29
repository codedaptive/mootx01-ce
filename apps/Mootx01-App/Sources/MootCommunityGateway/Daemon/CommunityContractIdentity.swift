import Foundation

public enum CommunityContractIdentity {
    public static let contractID = "com.simple-machines.mootx01.community"
    public static let contractVersion = "1.4.0"
    public static let fixtureDigestAlgorithm = "sha256"
    public static let fixtureDigest = "698a528364a17ba98e5376ac194704a500d4520cbc03958de9532a6291d9e27b"
    public static let method = "moot_community_contract_identity"

    public enum Verdict: Sendable, Equatable {
        case accepted
        case incompatible
        case failed
    }

    // macOS-only: DaemonDescriptor is macOS-only, and the only callers are the
    // macOS CommunityDaemonConnector and macOS-host tests. The identity constants
    // and Verdict above stay cross-platform.
    #if os(macOS)
    /// Verify the contract and bind its response to the descriptor that passed
    /// the authenticated readiness ceremony. Unknown, incomplete, or widened
    /// responses fail; version, digest, or identity disagreement is explicitly
    /// incompatible and never negotiated down.
    public static func verify(
        caller: any MootEstateCalling,
        descriptor: DaemonDescriptor
    ) async -> Verdict {
        let call = await caller.callToolFull(method, arguments: [:])
        guard !call.isError, let object = call.structured?.objectValue else {
            return .failed
        }
        let expectedKeys: Set<String> = [
            "contractID",
            "contractVersion",
            "fixtureDigestAlgorithm",
            "fixtureDigest",
            "daemonInstanceID",
            "estateID",
        ]
        guard Set(object.keys) == expectedKeys,
              let contractID = object["contractID"]?.stringValue,
              let contractVersion = object["contractVersion"]?.stringValue,
              let digestAlgorithm = object["fixtureDigestAlgorithm"]?.stringValue,
              let digest = object["fixtureDigest"]?.stringValue,
              let daemonInstanceRaw = object["daemonInstanceID"]?.stringValue,
              let daemonInstanceID = UUID(uuidString: daemonInstanceRaw),
              let estateRaw = object["estateID"]?.stringValue,
              let estateID = UUID(uuidString: estateRaw) else {
            return .failed
        }
        guard contractID == Self.contractID,
              contractVersion == Self.contractVersion,
              digestAlgorithm == Self.fixtureDigestAlgorithm,
              digest == Self.fixtureDigest,
              daemonInstanceID == descriptor.instanceIdentifier,
              estateID == descriptor.estateIdentifier else {
            return .incompatible
        }
        return .accepted
    }
    #endif // os(macOS)
}
