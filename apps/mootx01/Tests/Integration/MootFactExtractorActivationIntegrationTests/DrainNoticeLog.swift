#if os(macOS) && canImport(CoreAI)
import Synchronization

/// The lines a drain's model-lane activation logs, captured by the drain tests
/// (DrainWithMootAITests, DrainWithoutMootAITests) through their `log` closure.
final class DrainNoticeLog: Sendable {
    let lines = Mutex<[String]>([])
}
#endif
