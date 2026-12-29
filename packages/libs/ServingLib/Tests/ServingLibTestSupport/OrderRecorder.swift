import Synchronization

package final class OrderRecorder: Sendable {
    private let names = Mutex<[String]>([])

    package init() {}

    package func record(_ name: String) { names.withLock { $0.append(name) } }

    package var recorded: [String] { names.withLock { $0 } }
}
