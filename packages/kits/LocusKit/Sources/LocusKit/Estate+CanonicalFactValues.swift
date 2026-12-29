import Foundation
import CryptoKit
import PersistenceKit
import SubstrateTypes

public extension Estate {
    /// Hydrate optional payloads only for caller-authorized fact IDs.
    func canonicalFactValues(factIDs: [String]) async throws -> [String: KGFactCanonicalValue] {
        guard !factIDs.isEmpty, try await store.storage.currentSchemaVersion(for: FactCanonicalValueStore.schemaDeclaration.kitID) > 0 else { return [:] }
        return try await FactCanonicalValueStore.values(factIDs: factIDs, rowStore: store.storage.rowStore)
    }
}
