import Foundation

public enum WingLexiconError: Error, Sendable, Equatable {
    case invalidWingID, invalidCohort, dirty, unavailable, changedCohort, workLimit
    case corruptPayload
}
