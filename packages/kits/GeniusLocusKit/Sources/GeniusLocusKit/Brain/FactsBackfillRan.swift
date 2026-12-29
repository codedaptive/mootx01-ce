struct FactsBackfillRan: Sendable {
    let facts: [(id: String, facts: String)]
    let read: Int
    let next: String?
}
