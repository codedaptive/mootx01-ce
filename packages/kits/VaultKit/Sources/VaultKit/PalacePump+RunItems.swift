import OSLog

extension PalacePump {
    /// Run the canonical four-noun pump: drift gate → enqueue the injected
    /// `[PalaceItem]` stream → paced drain with per-noun round-trip verify.
    /// The caller (operator driver) supplies the items (the read seam); the
    /// pump owns the wire format and verification.
    ///
    /// - Parameter items: the full noun stream from the driver's EstateReader.
    /// - Returns: the run result (per-item outcomes; `withheldSecretTier` 0 —
    ///   the driver decides the read scope and reports any withholding).
    /// - Throws: ``PalacePumpError/driftDetected`` (nothing written),
    ///   ``PalacePumpError/counterExhausted(_:)`` (nothing written to
    ///   MemPalace; jobs enqueued before it stay queued), or a transport error.
    public func runItems(_ items: [PalaceItem]) async throws -> PalacePumpResult {
        try await checkDrift()
        _ = try await enqueueItems(items)
        let results = try await drainItems()
        Self.log.info("four-noun pump complete: \(results.count, privacy: .public) items, \(results.filter { $0.verified }.count, privacy: .public) verified, \(results.filter { $0.drawerID == nil }.count, privacy: .public) failed")
        return PalacePumpResult(items: results, withheldSecretTier: 0)
    }
}
