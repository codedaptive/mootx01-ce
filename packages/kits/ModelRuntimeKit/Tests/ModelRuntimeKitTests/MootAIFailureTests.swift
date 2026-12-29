import Testing
@testable import ModelRuntimeKit

/// What each failure of the child prints. Rust twin:
/// `mootai_child::tests::display_tests::a_failure_prints_its_message`.
struct MootAIFailureTests {

/// The child's own failures and its error answers print their message alone;
/// a start refused past the reap deadline names the pid and the seconds waited.
@Test("a failure prints its message", arguments: [
    (MootAIFailure.unavailable("mootai executable is unavailable"), "mootai executable is unavailable"),
    (.inferenceFailed("mootai child died twice on one request: pipe ended"),
     "mootai child died twice on one request: pipe ended"),
    (.malformedResponse("mootai answered out of protocol: x"), "mootai answered out of protocol: x"),
    (.timedOut("mootai request deadline exceeded"), "mootai request deadline exceeded"),
    (.answered(code: "waiting", message: "the Neural Engine refused p"), "the Neural Engine refused p"),
    (.previousChildNotExited(processID: 42, waitedSeconds: 5.0),
     "mootai: the previous child 42 has not exited 5.0 s after its kill"),
])
func aFailurePrintsItsMessage(_ failure: MootAIFailure, _ expected: String) {
    #expect(failure.description == expected)
}
}
