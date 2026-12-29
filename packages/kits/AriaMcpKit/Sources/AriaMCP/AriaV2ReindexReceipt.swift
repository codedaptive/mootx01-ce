/// The public receipt for an asynchronous reindex launch.  A reindex has no
/// completed-count at dispatch time; it is either newly running or already
/// owned by the process-wide in-flight guard.
enum AriaV2ReindexReceipt: String, Sendable, Equatable {
    case running
    case alreadyRunning = "already_running"
}
