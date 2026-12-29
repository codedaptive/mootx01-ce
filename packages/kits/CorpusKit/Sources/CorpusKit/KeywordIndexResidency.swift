public enum KeywordIndexResidency: Sendable, Equatable {
    case resident
    case nonResident(Reason)
}
