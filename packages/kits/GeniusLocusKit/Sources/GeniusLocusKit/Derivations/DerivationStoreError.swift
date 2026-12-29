public enum DerivationStoreError: Error, Sendable, Equatable {
    case invalid(String)
    case collision(String)
    case sourceChanged
}
