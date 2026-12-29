import OSLog

extension DrawerStore {
    public func subjectDebtBatch(limit: Int) async throws -> [Drawer] {
        try await subjectDebtBatch(limit: limit, includingPipelines: [])
    }

    public func subjectDebtBatch(
        limit: Int, includingPipelines pipelines: [String]
    ) async throws -> [Drawer] {
        try await subjectDebtBatch(limit: limit, includingPipelines: pipelines, refusedBy: nil)
    }

    public func subjectDebtBatch(
        limit: Int, includingPipelines pipelines: [String], refusedBy: String?
    ) async throws -> [Drawer] {
        guard limit > 0 else { return [] }
        let debt = Self.subjectDebtPredicate(includingPipelines: pipelines, refusedBy: refusedBy)
        var window = limit
        var totalFlagged = 0
        var healthySeen = Set<String>()
        while true {
            let page = try await subjectDebtPage(where: debt, limit: window)
            let outcome = try await flagSubjectNotSubject(ids: page.undecodableIDs, where: debt)
            totalFlagged += outcome.flagged
            let newHealthy = Set(outcome.healthyIDs).subtracting(healthySeen)
            healthySeen.formUnion(newHealthy)
            let stuck = page.rowsSeen - page.drawers.count - outcome.flagged - outcome.healthyIDs.count
            if outcome.flagged > 0 || !newHealthy.isEmpty { continue }
            if page.rowsSeen == window, limit + stuck > window {
                window = limit + stuck
                continue
            }
            if totalFlagged > 0 {
                drawerStoreLog.warning(
                    "[subjectDebtBatch] flagged \(totalFlagged, privacy: .public) undecodable subject-debt rows not subject")
            }
            return Array(page.drawers.prefix(limit))
        }
    }
}
