import ServingLib

struct TaskServingSleeper: ServingSleeper {
    func sleep(for duration: Duration) async throws {
        try await Task.sleep(for: duration)
    }
}
