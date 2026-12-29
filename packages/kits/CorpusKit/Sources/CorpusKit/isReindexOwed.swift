import PersistenceKit

package func isReindexOwed(storage: any Storage) async throws -> Bool {
    let flag = try await storage.rowStore.query(
        table: "manifest",
        where: .eq(Column(table: "manifest", name: "key"), .text(reindexManifestKey)),
        orderBy: [], limit: 1, offset: nil)
    switch flag.first?["value"] {
    case .text(let value): return value == "1"
    case .int(let value): return value != 0
    default: return false
    }
}
