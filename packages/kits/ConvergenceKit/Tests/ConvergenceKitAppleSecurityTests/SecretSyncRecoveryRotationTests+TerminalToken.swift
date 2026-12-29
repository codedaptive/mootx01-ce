import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryRotationTests {
  @Test("unsigned and authorization break-glass paths share one terminal token")
  func breakGlassCrossMethodReplay() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let handle = try await confirmedBreakGlass(
      custody,
      fixture: fixture,
      current: current
    )
    let request = try breakGlassRequest(
      handle,
      fixture: fixture,
      current: current
    )
    _ = try await custody.stageBreakGlassAuthorization(
      request,
      intent: handle.intent,
      freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
    )
    await #expect(throws: SecretSyncRecoveryError.alreadyConsumed) {
      _ = try await custody.stageBreakGlass(
        request,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }

    let second = fixture.custody()
    let secondCurrent = try await enroll(second, fixture: fixture)
    let secondHandle = try await confirmedBreakGlass(
      second,
      fixture: fixture,
      current: secondCurrent
    )
    let secondRequest = try breakGlassRequest(
      secondHandle,
      fixture: fixture,
      current: secondCurrent
    )
    _ = try await second.stageBreakGlass(
      secondRequest,
      freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
    )
    await #expect(throws: SecretSyncRecoveryError.alreadyConsumed) {
      _ = try await second.stageBreakGlassAuthorization(
        secondRequest,
        intent: secondHandle.intent,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }
  }

  @Test("concurrent break-glass paths admit exactly one terminal operation")
  func breakGlassConcurrentCrossMethod() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let confirmed = try await confirmedBreakGlass(
      custody,
      fixture: fixture,
      current: current
    )
    let request = try breakGlassRequest(
      confirmed,
      fixture: fixture,
      current: current
    )
    let intent = confirmed.intent
    let successes = await withTaskGroup(of: Bool.self) { group in
      group.addTask {
        do {
          _ = try await custody.stageBreakGlass(
            request,
            freshnessAnchor: U6BFreshnessAnchor(
              commitment: fixture.freshness
            )
          )
          return true
        } catch {
          return false
        }
      }
      group.addTask {
        do {
          _ = try await custody.stageBreakGlassAuthorization(
            request,
            intent: intent,
            freshnessAnchor: U6BFreshnessAnchor(
              commitment: fixture.freshness
            )
          )
          return true
        } catch {
          return false
        }
      }
      var count = 0
      for await succeeded in group where succeeded { count += 1 }
      return count
    }
    #expect(successes == 1)
  }

  @Test("authorization output failure occurs after irreversible consumption")
  func breakGlassAuthorizationOutputFailure() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody(failOutput: true)
    let current = try SecretSyncRecoverySeedDerivation().derive(
      masterSeed: Data(0..<32),
      recoveryRecipientID: UUID(
        uuidString: "67000000-0000-0000-0000-000000000006"
      )!
    ).descriptor
    let confirmed = try await confirmedBreakGlass(
      custody,
      fixture: fixture,
      current: current
    )
    let request = try breakGlassRequest(
      confirmed,
      fixture: fixture,
      current: current
    )
    let intent = confirmed.intent
    await #expect(throws: SecretSyncRecoveryError.outputFailure) {
      _ = try await custody.stageBreakGlassAuthorization(
        request,
        intent: intent,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }
    await #expect(throws: SecretSyncRecoveryError.alreadyConsumed) {
      _ = try await custody.stageBreakGlassAuthorization(
        request,
        intent: intent,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }
  }
}
