extension GrantStore.GrantStoreError: CustomStringConvertible {
    /// The Rust `Display` twin for a grant row that cannot be read.
    var description: String {
        switch self {
        case .corruptRow(let detail): "corrupt grant row: \(detail)"
        case .corruptIssuedAt(let storedText): "grants.issued_at is not an ISO-8601 date: \(storedText)"
        }
    }
}
