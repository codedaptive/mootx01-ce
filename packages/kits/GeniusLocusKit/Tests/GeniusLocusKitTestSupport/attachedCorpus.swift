import CorpusKit
import PersistenceKit
import GeniusLocusKit

/// Builds an attached, whole-content corpus over the estate's drawers: the mode
/// GeniusLocusKit's own estates use (`wireSubstores`), and the only one
/// `registerCorpus` accepts. It indexes on the estate's own storage
/// unless `storage` names another one; the drawers are still read from the
/// estate. The caller registers it.
public func attachedCorpus(_ kit: GeniusLocusKit, _ handle: EstateHandle,
                           models: [EmbeddingModel] = [.default],
                           storage: (any Storage)? = nil) async throws -> CorpusContentEngine {
    let estateStorage = await kit.storages[handle]
    guard let indexStorage = storage ?? estateStorage else {
        throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
    }
    return try await CorpusContentEngine(
        storage: indexStorage,
        configuration: CorpusContentConfiguration(mode: .attached, indexUnit: .wholeContent),
        source: LocusDrawerCorpusContentSource(estate: try await kit.estate(for: handle)),
        models: models)
}
