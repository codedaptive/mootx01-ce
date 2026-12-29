import MootProductIdentity
import OSLog

/// Logging: OSLog, subsystem per project convention, category = module name,
/// and NOTHING dynamic that could carry a path, key, account, or lease value.
/// Every dynamic interpolation in this module is `.public`
/// AND drawn from closed enum/classification sets, so redaction never depends
/// on a call-site remembering a privacy annotation for secret material —
/// secrets simply never reach the logger.
enum ProviderLog {
    static let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootDaemonProvider")
}
