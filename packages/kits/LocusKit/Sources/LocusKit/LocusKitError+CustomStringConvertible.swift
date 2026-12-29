import Foundation

extension LocusKitError: CustomStringConvertible {
    public var description: String {
        switch self {
        case .databaseUnavailable(let msg):
            return "database unavailable: \(msg)"
        case .drawerNotFound(let id):
            return "drawer not found: \(id)"
        case .tunnelNotFound(let id):
            return "tunnel not found: \(id)"
        case .diaryEntryNotFound(let id):
            return "diary entry not found: \(id)"
        case .recallTraceItemNotFound(let id):
            return "recall trace item not found: \(id)"
        case .sqliteError(let msg):
            return "SQLite error: \(msg)"
        case .migrationRequired(let stored, let required):
            return "LocusKit schema \(stored) is older than the current \(required); run mootx01 upgrade"
        case .schemaTooNew(let found, let expected):
            return "schema version \(found) is newer than expected \(expected)"
        case .invalidContent(let msg):
            return "InvalidContent: \(msg)"
        case .disciplineViolation(let from, let to, let reason):
            return "discipline violation (\(from)→\(to)): \(reason)"
        case .corruptStoredValue(let table, let column, let storedText):
            return "corrupt stored value in \(table).\(column): '\(storedText)'"
        case .notSupported(let msg):
            return "not supported: \(msg)"
        case .withdrawnDatasetHandle(let datasetId):
            return "dataset handle withdrawn: \(datasetId.uuidString)"
        case .tunnelNoLongerProposed(let id):
            return "tunnel no longer proposed: \(id)"
        case .hlcCounterExhausted:
            return "HLC counter exhausted: the estate clock cannot draw another stamp"
        }
    }
}
