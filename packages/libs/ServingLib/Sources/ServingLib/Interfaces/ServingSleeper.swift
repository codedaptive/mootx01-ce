public protocol ServingSleeper: Sendable {
    func sleep(for duration: Duration) async throws
}
