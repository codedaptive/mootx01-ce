import Synchronization

final class LineRecorder: Sendable {
    private let values = Mutex<[String]>([])

    func append(_ value: String) {
        values.withLock { $0.append(value) }
    }

    func snapshot() -> [String] {
        values.withLock { $0 }
    }
}
