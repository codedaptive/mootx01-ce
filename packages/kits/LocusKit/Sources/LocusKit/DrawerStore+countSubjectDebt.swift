import PersistenceKit

extension DrawerStore {
    public func countSubjectDebt() async throws -> Int {
        try await countSubjectDebt(includingPipelines: [])
    }

    public func countSubjectDebt(includingPipelines pipelines: [String]) async throws -> Int {
        try await countSubjectDebt(includingPipelines: pipelines, refusedBy: nil)
    }

    public func countSubjectDebt(includingPipelines pipelines: [String], refusedBy: String?) async throws -> Int {
        try await storage.rowStore.count(
            table: "drawers",
            where: Self.subjectDebtPredicate(includingPipelines: pipelines, refusedBy: refusedBy))
    }
}
