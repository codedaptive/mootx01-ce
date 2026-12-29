import GeniusLocusKit
import PersistenceKit

extension AriaResident {
    static func dutyFailureLine(_ kind: DutyKind, error: String, secret: String?) -> String {
        "AriaResident duty \(kind.rawValue) failed: \(redactPostgresSecrets(error, connectionString: secret))"
    }
}
