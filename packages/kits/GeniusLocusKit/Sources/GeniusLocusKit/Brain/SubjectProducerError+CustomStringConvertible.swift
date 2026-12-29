extension SubjectProducerError: CustomStringConvertible {
    /// The Rust `Display` twin distinguishes a refused drawer from an unavailable producer.
    public var description: String {
        switch self {
        case .refused(let reason): "refused: \(reason)"
        case .unavailable(let reason): "unavailable: \(reason)"
        }
    }
}
