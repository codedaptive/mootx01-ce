public enum EscrowDecision: Sendable, Equatable {
    case useEscrowedKeyAfterReadOnlyVerify
    case moveWithoutKey
    case refuse(EscrowRefusal)
}
