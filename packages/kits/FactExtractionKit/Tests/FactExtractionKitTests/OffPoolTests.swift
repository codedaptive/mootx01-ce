import Foundation
import Testing
@testable import FactExtractionKit
import FactExtractionKitTestSupport

@Suite struct OffPoolTests {
    /// A failed expectation in the body is attributed to the running test.
    @Test func recordsExpectationsOnTheRunningTest() async throws {
        await withKnownIssue {
            try await offPool {
                #expect(Bool(false))
            }
        }
    }

    /// The body runs on the helper's own thread, not a cooperative-pool or main thread, and still in the
    /// calling test's task, which is what keeps its expectations attributed to the test.
    @Test func runsOutsideTheCooperativePool() async throws {
        let (thread, inTask, onMain) = try await offPool {
            (Thread.current.name, withUnsafeCurrentTask { $0 != nil }, Thread.isMainThread)
        }
        #expect(thread == offPoolThreadName)
        #expect(inTask)
        #expect(!onMain)
    }

    /// The body's return value reaches the caller.
    @Test func returnsTheBodyValue() async throws {
        let value = try await offPool { 42 }
        #expect(value == 42)
    }

    /// The body's error reaches the caller unchanged.
    @Test func rethrowsTheBodyError() async {
        enum ProbeError: Error, Equatable { case expected }
        await #expect(throws: ProbeError.expected) {
            try await offPool { () -> Int in
                throw ProbeError.expected
            }
        }
    }
}
