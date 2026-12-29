import Synchronization
import ServingLib

package final class StandInStderrLineSink: StderrLineSink {
    private let values = Mutex<[String]>([])

    package init() {}

    package func writeLine(_ line: String) {
        values.withLock { $0.append(line) }
    }

    package func snapshot() -> [String] {
        values.withLock { $0 }
    }
}
