import Foundation
import ServingLib
import Testing
@testable import AriaMCP

@Suite("ARIA v2 orchestration lower-failure refusal")
struct AriaV2OrchestrationLowerFailureRefusalTests {
    @Test("synthesize lower failure is orchestration_unavailable")
    func synthesizeLowerFailureIsOrchestrationUnavailable() async {
        let service = AriaV2Orchestration(
            provider: FailingProvider(),
            context: .init(estateID: UUID(), serverIdentity: "server", sessionID: "session",
                           now: { Date(timeIntervalSince1970: 1_700_000_000) }))
        let response: JSONValue?
        let thrown: String
        do {
            response = try await service.synthesize(arguments: .object([:]))
            thrown = "none"
        } catch {
            response = nil
            thrown = String(describing: error)
        }

        let error = response?.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(error?["code"] == .string("orchestration_unavailable"), "unexpected thrown error: \(thrown)")
        #expect(response?.objectValue?["isError"] == .bool(true))
        #expect(error?["message"] == .string("The selected typed orchestration operation is unavailable."))
        #expect(error?["retryable"] == .bool(true))
    }

    private enum LowerFailure: Error { case unavailable }

    private struct FailingProvider: AriaV2OrchestrationProvider {
        func synthesize(_ request: AriaV2SynthesizeRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2SynthesisData {
            throw LowerFailure.unavailable
        }
        func runMigration(_ request: AriaV2RunMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationData {
            throw LowerFailure.unavailable
        }
        func confirmMigration(_ request: AriaV2ConfirmMigrationRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2MigrationConfirmationData {
            throw LowerFailure.unavailable
        }
        func federatedSearch(_ request: AriaV2FederatedSearchRequest, context: AriaV2OrchestrationContext) async throws -> AriaV2FederatedSearchData {
            throw LowerFailure.unavailable
        }
    }
}
