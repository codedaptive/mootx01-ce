import MootProductIdentity
import OSLog

private let postgresRowStoreLog = Logger(
    subsystem: MootProductIdentity.Logging.subsystem,
    category: "PersistenceKitPostgreSQL.RowStore")

func logPostgresSkipSummary(_ line: String) {
    postgresRowStoreLog.warning("\(line, privacy: .public)")
}
