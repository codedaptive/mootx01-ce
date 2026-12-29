/// An all-or-nothing read receipt for strict transcript rerank.
///
/// `servingGeneration` pins the exact serving lane read by `rows`; callers
/// must revalidate this receipt immediately before treating a strict rerank
/// as applied. `malformedRows` retains evidence which the tolerant
/// `spanVectors` API intentionally omits.
public struct StrictSpanVectorSnapshot: Sendable, Equatable {
    public let modelID: String
    public let servingGeneration: Int64
    public let rows: [String: [SpanVectorRow]]
    public let malformedRows: [StrictSpanVectorMalformedRow]

    public init(
        modelID: String,
        servingGeneration: Int64,
        rows: [String: [SpanVectorRow]],
        malformedRows: [StrictSpanVectorMalformedRow]
    ) {
        self.modelID = modelID
        self.servingGeneration = servingGeneration
        self.rows = rows
        self.malformedRows = malformedRows
    }
}
