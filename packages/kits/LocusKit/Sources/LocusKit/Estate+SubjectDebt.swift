import Foundation

extension Estate {

    /// Write one drawer's subject line. Estate-level pass-through
    /// over `DrawerStore.setSubjectRepresentation` — the seam the filing
    /// surface, backfill, and any subject rider write through.
    /// No container-fingerprint rollup: the rollup exists because recall
    /// FILTERS on bit 19, and nothing filters on subject presence.
    ///
    /// - Returns: Count of rows updated (0 = drawer not found).
    @discardableResult
    public func setSubjectRepresentation(
        drawerId: String,
        subject: String,
        pipelineVersion: String,
        at generatedAt: Date
    ) async throws -> Int {
        try await store.setSubjectRepresentation(
            drawerId: drawerId,
            subject: subject,
            pipelineVersion: pipelineVersion,
            at: generatedAt)
    }

    /// Producer-contract regeneration count for live, non-empty-content drawers:
    /// absent subject, NULL producer provenance, or a version different from
    /// `pipelineVersion`. NULL provenance counts for every requested producer.
    /// Estate-level pass-through over `DrawerStore.countMissingSubject`.
    public func countMissingSubject(pipelineVersion: String) async throws -> Int {
        try await store.countMissingSubject(pipelineVersion: pipelineVersion)
    }

    // ── Anomalous flag (bit 26, anomalous-flag recall prefilter) ───────

    /// Set or clear the `isAnomalous` flag (bit 26) on one drawer.
    ///
    /// Pass-through over `DrawerStore.setAnomalousFlag`. This is the
    /// seam GeniusLocusKit's anomaly-flag sweep (LOCUSKIT_INTERFACE, Anomalous-flag write primitive) writes through
    /// after computing per-room cohesion z-scores via SubstrateML.
    ///
    /// A derived-signal write: no audit event, no supersession cascade,
    /// no lifecycle or lineage field touched, and no content digest bump.
    /// `now` stamps the source transaction (the observer's derived rows);
    /// bit 26 itself carries no timestamp. `rebuildAll` at estate reopen recomputes
    /// `operationalAND` from scratch; the anomaly sweep owns bit 26 and
    /// no fingerprint-store pre-computation is required for the recall
    /// filter to work (filter is applied per-hit after hydration).
    ///
    /// - Parameters:
    ///   - drawerId: The `Drawer.id` whose flag should change.
    ///   - anomalous: `true` sets bit 26; `false` clears it.
    ///   - now: The caller's instant for the source transaction's derived rows.
    /// - Returns: Count of rows updated (0 = drawer not found; 1 = success).
    @discardableResult
    public func setAnomalousFlag(
        drawerId: String,
        anomalous: Bool,
        now: Date
    ) async throws -> Int {
        try await store.setAnomalousFlag(drawerId: drawerId, anomalous: anomalous, now: now)
    }

    /// Presence debt, NULL-only — the subject-backfill drain
    /// lane's `pending`. See `DrawerStore.countSubjectDebt`.
    public func countSubjectDebt() async throws -> Int {
        try await store.countSubjectDebt()
    }

    /// The subject-backfill sweep enumerator. See
    /// `DrawerStore.subjectDebtBatch(limit:)`.
    public func subjectDebtBatch(limit: Int) async throws -> [Drawer] {
        try await store.subjectDebtBatch(limit: limit)
    }

    /// Tier-aware variants. See the DrawerStore twins.
    public func countSubjectDebt(includingPipelines pipelines: [String]) async throws -> Int {
        try await store.countSubjectDebt(includingPipelines: pipelines)
    }

    public func subjectDebtBatch(
        limit: Int, includingPipelines pipelines: [String]
    ) async throws -> [Drawer] {
        try await store.subjectDebtBatch(limit: limit, includingPipelines: pipelines)
    }

    /// One producer's debt count and sweep enumerator: the tier-aware
    /// forms minus the rows that producer refused. See the DrawerStore twins.
    public func countSubjectDebt(includingPipelines pipelines: [String], refusedBy: String?) async throws -> Int {
        try await store.countSubjectDebt(includingPipelines: pipelines, refusedBy: refusedBy)
    }

    public func subjectDebtBatch(
        limit: Int, includingPipelines pipelines: [String], refusedBy: String?
    ) async throws -> [Drawer] {
        try await store.subjectDebtBatch(limit: limit, includingPipelines: pipelines, refusedBy: refusedBy)
    }

    /// Rows `pipelineVersion` refused. See `DrawerStore.countSubjectRefused`.
    public func countSubjectRefused(pipelineVersion: String) async throws -> Int {
        try await store.countSubjectRefused(pipelineVersion: pipelineVersion)
    }

    /// Record a producer's refusal on one drawer. See
    /// `DrawerStore.markSubjectRefused`.
    @discardableResult
    public func markSubjectRefused(
        drawerId: String, pipelineVersion: String, reason: String, at refusedAt: Date
    ) async throws -> Int {
        try await store.markSubjectRefused(
            drawerId: drawerId, pipelineVersion: pipelineVersion, reason: reason, at: refusedAt)
    }
}
