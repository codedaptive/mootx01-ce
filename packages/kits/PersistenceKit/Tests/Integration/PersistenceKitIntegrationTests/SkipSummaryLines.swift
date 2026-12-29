import Synchronization

final class SkipSummaryLines: Sendable {
    let lines = Mutex<[String]>([])
}
