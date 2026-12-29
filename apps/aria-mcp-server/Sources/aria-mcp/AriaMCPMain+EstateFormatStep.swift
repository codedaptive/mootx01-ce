import GeniusLocusKit
import PersistenceKit

extension AriaMCPMain {
    static func formatStep(for state: EstateDatabaseState) throws -> FormatStep {
        switch state {
        case .new(let token): return .create(token)
        case .stamped(let found):
            try admitEstateStamp(found)
            return .prepare
        case .migrationRequired: throw EstateFormatError.migrationRequired(current: .current, cause: .unstamped)
        case .notAnEstate: throw CreationRefusal.notAnEstate
        }
    }

    static func formatStep(classifying storage: any Storage) async throws -> FormatStep {
        try formatStep(for: try await EstateDatabaseClassifier.classify(storage: storage))
    }
}
