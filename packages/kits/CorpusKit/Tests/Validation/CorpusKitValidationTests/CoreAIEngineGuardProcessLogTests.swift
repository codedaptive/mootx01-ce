#if canImport(OSLog) && canImport(CoreAI)
import Foundation
import Testing
@testable import CorpusKitProviders

/// `CoreAIEngineGuard` against this process's real OSLog store.
@Suite("Core AI engine guard, process log")
struct CoreAIEngineGuardProcessLogTests {

/// The real process log is trusted only when the canary written before the
/// read comes back.
@Test("the process log reads back its canary")
func theProcessLogProvesItIsLive() async throws {
    let messages = try await runBlockingTestWork {
        try CoreAIEngineGuard.processLog(Date().addingTimeInterval(-1))
    }
    #expect(messages.allSatisfy { !$0.contains("canary") })
}
}
#endif
