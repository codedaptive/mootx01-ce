#if canImport(FoundationModels)
import GeniusLocusKit

@available(macOS 26.0, iOS 26.0, *)
public actor NeverAnsweringSubjectSession: SubjectModelSession {
    private var calls = 0

    public init() {}

    public func respond(to prompt: String) async throws -> String {
        calls += 1
        for await _ in AsyncStream<Void>(Void.self, { _ in }) {}
        throw CancellationError()
    }

    public func callCount() -> Int { calls }
}
#endif
