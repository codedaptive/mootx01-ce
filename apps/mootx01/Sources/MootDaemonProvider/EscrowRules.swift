import AriaMCP
import ServingLib

public enum EscrowRules {

    public static func judge(
        encryption: EncryptionPosture,
        escrowRead: @autoclosure () -> KeychainReadResult
    ) -> EscrowDecision {
        switch encryption {
        case .off:
            return .moveWithoutKey
        case .plaintext:
            return .refuse(.plaintextRequiresEncryptionUpgrade)
        case .contradictsManifest:
            return .refuse(.manifestContradictsFile)
        case .unreadable:
            return .refuse(.sourceUnreadable)
        case .encrypted:
            switch escrowRead() {
            case .found(let bytes):
                guard bytes.count == FirstPartyAuthProtocol.rootKeyByteCount else {
                    return .refuse(.keychainFatal)
                }
                return .useEscrowedKeyAfterReadOnlyVerify
            case .notFound:
                return .refuse(.keyAbsentForCiphertext)
            case .missingEntitlement, .interactionRequired, .unavailable:
                return .refuse(.keychainFatal)
            }
        }
    }
}
