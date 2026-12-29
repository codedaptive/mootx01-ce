import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryAdversarialTests {
  @Test("concurrent duplicate staging yields exactly one success")
  func concurrentDuplicate() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    let request = try RecoveryEnrollmentRequest(
      requestID: handle.requestID,
      recoveryRecipient: handle.recoveryRecipient,
      blindConfirmation: evidence
    )
    let successes = await withTaskGroup(of: Bool.self) { group in
      for _ in 0..<2 {
        group.addTask {
          do {
            _ = try await custody.stageEnrollment(request)
            return true
          } catch {
            return false
          }
        }
      }
      var values = [Bool]()
      for await value in group { values.append(value) }
      return values.filter { $0 }.count
    }
    #expect(successes == 1)
  }

  @Test("output failure occurs after irreversible consumption")
  func consumeBeforeOutput() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody(failOutput: true)
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    let request = try RecoveryEnrollmentRequest(
      requestID: handle.requestID,
      recoveryRecipient: handle.recoveryRecipient,
      blindConfirmation: evidence
    )
    await #expect(throws: SecretSyncRecoveryError.outputFailure) {
      _ = try await custody.stageEnrollment(request)
    }
    #expect(try await custody.globalRecoveryRecipient() == nil)
    await #expect(throws: SecretSyncRecoveryError.alreadyConsumed) {
      _ = try await custody.stageEnrollment(request)
    }
  }
}
