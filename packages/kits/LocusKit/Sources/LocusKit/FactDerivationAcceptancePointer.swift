/// The raw accepted-result pointer for one work-key digest.
public struct FactDerivationAcceptancePointer: Sendable, Equatable {
    /// The acceptance row's result identifier.
    public let resultID: String
    /// The acceptance row's source-revision digest.
    public let sourceRevisionDigest: String

    /// Creates a pointer from the acceptance row's two stored values.
    public init(resultID: String, sourceRevisionDigest: String) {
        self.resultID = resultID
        self.sourceRevisionDigest = sourceRevisionDigest
    }
}
