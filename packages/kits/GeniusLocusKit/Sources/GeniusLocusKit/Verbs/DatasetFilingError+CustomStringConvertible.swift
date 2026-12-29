extension DatasetFilingError: CustomStringConvertible {
    /// The Rust `Display` twin preserves the detail verbatim at every filing stage.
    public var description: String {
        switch self {
        case .storageUnavailable(let detail), .createFailed(let detail),
             .appendFailed(let detail), .handleFailed(let detail): detail
        }
    }
}
