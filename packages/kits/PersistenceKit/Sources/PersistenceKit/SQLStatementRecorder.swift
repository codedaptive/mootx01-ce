#if DEBUG
import Foundation

package final class SQLStatementRecorder: @unchecked Sendable {
    @TaskLocal package static var current: SQLStatementRecorder?
    private let lock = NSLock()
    private var statements: [String] = []

    package init() {}

    package func record(_ sql: String) {
        lock.withLock { statements.append(sql) }
    }

    package var recorded: [String] {
        lock.withLock { statements }
    }
}
#endif
