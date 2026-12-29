#if os(macOS)
import ServingLib

struct TaskSleeper: ServingSleeper {
    func sleep(for duration: Duration) async throws {
        try await Task.sleep(for: duration)
    }
}

#endif
