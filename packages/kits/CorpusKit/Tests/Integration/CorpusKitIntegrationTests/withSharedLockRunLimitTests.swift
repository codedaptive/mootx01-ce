// codechi:test zit
import Testing

@Suite struct SharedLockRunLimitTests {
    enum RunCase: CaseIterable {
        case inTime, overLimit, bodyThrows
    }

    struct BodyFailure: Error, Equatable {}

    @Test(arguments: RunCase.allCases)
    func withSharedLockRunLimitContract(_ runCase: RunCase) async throws {
        switch runCase {
        case .inTime:
            await #expect(throws: Never.self) {
                try await withSharedLockRunLimit(.seconds(60)) {}
            }
        case .overLimit:
            let limit: Duration = .milliseconds(50)
            try await withKnownIssue {
                try await withSharedLockRunLimit(limit) {
                    try? await Task.sleep(for: .seconds(2))
                }
            } matching: { issue in
                issue.comments.contains { $0.rawValue == "the test body ran past its \(limit) limit" }
            }
        case .bodyThrows:
            await #expect(throws: BodyFailure.self) {
                try await withSharedLockRunLimit(.seconds(60)) {
                    throw BodyFailure()
                }
            }
        }
    }
}
