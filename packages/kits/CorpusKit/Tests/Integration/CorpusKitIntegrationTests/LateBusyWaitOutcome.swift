enum LateBusyWaitOutcome: Sendable, Equatable {
    case drained
    case timedOut
    case failed(String)
    case stillWaiting
}
