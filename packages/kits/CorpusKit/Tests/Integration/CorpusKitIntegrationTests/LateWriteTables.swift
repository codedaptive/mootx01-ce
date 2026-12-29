import Synchronization

final class LateWriteTables: Sendable {
    let value = Mutex<Set<String>>([])
}
