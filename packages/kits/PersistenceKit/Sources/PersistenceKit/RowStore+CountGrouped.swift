public extension RowStore {
    func countGrouped(
        table: String,
        groupBy: GroupKey,
        where predicate: StoragePredicate?
    ) async throws -> [RowGroupCount] {
        throw StorageError.featureGated(feature: "countGrouped")
    }
}
