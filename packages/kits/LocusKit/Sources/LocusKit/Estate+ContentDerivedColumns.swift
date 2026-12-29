import Foundation

extension Estate {

    // MARK: - Content-derived columns and the span index bit (Encoder Rerank Program)

    /// Write (or clear) one drawer's SSC facts. Estate-level pass-through
    /// over `DrawerStore.setSSCFacts(_:for:now:)` — the seam the enrichment
    /// stage writes through after the drawer write. No container-fingerprint
    /// rollup: nothing filters on fact presence. The caller's `now` stamps
    /// the source transaction's derived rows.
    ///
    /// - Returns: Count of rows updated (0 = drawer not found).
    @discardableResult
    public func setSSCFacts(_ facts: String?, for drawerId: String, now: Date) async throws -> Int {
        try await store.setSSCFacts(facts, for: drawerId, now: now)
    }

    /// Set bit 27 (`spanIndexed`) on one drawer after the span-encode duty
    /// wrote its span rows. Estate-level pass-through over
    /// `DrawerStore.setSpanIndexed(drawerId:now:)`. No container-fingerprint
    /// rollup: recall does not filter on the bit; the duty reads it per row.
    /// The caller's `now` stamps the source transaction's derived rows.
    ///
    /// - Returns: Count of rows updated (0 = not found or already set).
    @discardableResult
    public func setSpanIndexed(drawerId: String, now: Date) async throws -> Int {
        try await store.setSpanIndexed(drawerId: drawerId, now: now)
    }

    /// The span-encode duty's work items (active, non-empty, bit 27 clear),
    /// oldest id first, paged by `afterDrawerID`. Pass-through
    /// over `DrawerStore.spanIndexDebtBatch`.
    public func spanIndexDebtBatch(limit: Int, afterDrawerID: String? = nil) async throws -> [Drawer] {
        try await store.spanIndexDebtBatch(limit: limit, afterDrawerID: afterDrawerID)
    }

    /// Count of drawers still awaiting span encoding — the span-encode
    /// drain's `pending`. Pass-through over `DrawerStore.countSpanIndexDebt`.
    public func countSpanIndexDebt() async throws -> Int {
        try await store.countSpanIndexDebt()
    }

    /// Set or clear kg-fact bit 14 (`factVectorsIndexed`) on one fact.
    /// Pass-through over `DrawerStore.setFactVectorsIndexed(factID:indexed:)`.
    ///
    /// - Returns: Count of rows updated (0 = not found or already so).
    @discardableResult
    public func setFactVectorsIndexed(factID: String, indexed: Bool) async throws -> Int {
        try await store.setFactVectorsIndexed(factID: factID, indexed: indexed)
    }

    /// The span-encode duty's fact work items (active, bit 14 clear), oldest
    /// id first, paged by `afterFactID`. Pass-through
    /// over `DrawerStore.factVectorDebtBatch`.
    public func factVectorDebtBatch(limit: Int, afterFactID: String? = nil) async throws -> [KGFact] {
        try await store.factVectorDebtBatch(limit: limit, afterFactID: afterFactID)
    }

    /// Count of active facts still owed their two span vectors: the
    /// `facts.vectors` drain's `pending`. Pass-through
    /// over `DrawerStore.countFactVectorDebt`.
    public func countFactVectorDebt() async throws -> Int {
        try await store.countFactVectorDebt()
    }

    /// Ids of retired facts whose span vectors are still to be deleted (bit 14 set),
    /// oldest id first, paged by `afterFactID`.
    /// Pass-through over `DrawerStore.retiredFactVectorHolders`.
    public func retiredFactVectorHolders(limit: Int, afterFactID: String? = nil) async throws -> [String] {
        try await store.retiredFactVectorHolders(limit: limit, afterFactID: afterFactID)
    }

    /// Count of retired facts whose span vectors are still to be deleted. Pass-through
    /// over `DrawerStore.countRetiredFactVectorHolders`.
    public func countRetiredFactVectorHolders() async throws -> Int {
        try await store.countRetiredFactVectorHolders()
    }

    /// Mark one drawer settled for the active distilled-fact recipe. The
    /// caller's `now` stamps the source transaction's derived rows.
    @discardableResult
    public func setFactsExtracted(drawerId: String, now: Date) async throws -> Int {
        try await store.setFactsExtracted(drawerId: drawerId, now: now)
    }

    /// Compare-and-set settlement used after inference and fact filing.
    /// The caller's `now` stamps the source transaction's derived rows.
    @discardableResult
    public func setFactsExtracted(
        drawerId: String, ifContentMatches expectedContent: String, now: Date
    ) async throws -> Int {
        try await store.setFactsExtracted(
            drawerId: drawerId, ifContentMatches: expectedContent, now: now)
    }

    /// Bounded deterministic fact-extraction debt batch.
    public func factExtractionDebtBatch(
        limit: Int, afterDrawerID: String? = nil
    ) async throws -> [Drawer] {
        try await store.factExtractionDebtBatch(limit: limit, afterDrawerID: afterDrawerID)
    }

    /// Estate-wide count of drawers awaiting distilled fact extraction.
    public func countFactExtractionDebt() async throws -> Int {
        try await store.countFactExtractionDebt()
    }

    /// Settle one source as rejected by the active recipe (bits 28 and 29).
    /// Pass-through over `DrawerStore.markFactExtractionRejected`; `now`
    /// stamps the source transaction's derived rows.
    public func markFactExtractionRejected(
        sourceID: String, expectedContent: String, recipeID: String, now: Date
    ) async throws -> Int? {
        try await store.markFactExtractionRejected(
            sourceID: sourceID, expectedContent: expectedContent, recipeID: recipeID, now: now)
    }

    /// Settle one source from a peer result this device accepted (bit 28
    /// alone, recipe-guarded). Pass-through over
    /// `DrawerStore.markFactExtractionSettled`; `now` stamps the source
    /// transaction's derived rows.
    public func markFactExtractionSettled(
        sourceID: String, expectedContent: String, recipeID: String, now: Date
    ) async throws -> Int? {
        try await store.markFactExtractionSettled(
            sourceID: sourceID, expectedContent: expectedContent, recipeID: recipeID, now: now)
    }

    /// Live drawers the active recipe rejected (bit 29 set).
    public func countFactExtractionRejected() async throws -> Int {
        try await store.countFactExtractionRejected()
    }
}
