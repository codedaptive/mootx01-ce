enum MonitoringMigrationArm: Sendable, Equatable {
    case flipOn
    case markUnknown
    case markDefault

    static func select(monitoring: String?, source: String?) -> MonitoringMigrationArm? {
        switch (monitoring, source) {
        case ("0", "default"): .flipOn
        case ("0", nil): .markUnknown
        case (_, nil): .markDefault
        default: nil
        }
    }
}
