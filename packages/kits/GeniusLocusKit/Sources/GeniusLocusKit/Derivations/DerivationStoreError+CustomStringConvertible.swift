extension DerivationStoreError: CustomStringConvertible {
    /// The Rust `Display` twin for derivation store refusals.
    public var description: String {
        switch self {
        case .invalid(let detail): "invalid derivation: \(detail)"
        case .collision(let detail): "derivation collision: \(detail)"
        case .sourceChanged: "derivation source changed"
        }
    }
}
