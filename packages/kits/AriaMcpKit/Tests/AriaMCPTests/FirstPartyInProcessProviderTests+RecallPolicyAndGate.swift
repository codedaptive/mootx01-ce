// FirstPartyInProcessProviderTests+RecallPolicyAndGate.swift: recall-policy narrowing, name ownership and the shared admission gate on both paths.

import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import ServingLib
@testable import AriaMCP

extension FirstPartyInProcessProviderTests {

    // MARK: - Recall policy narrowing

    @Test("the authority narrows the owner's no-grant policy, and both paths see the same policy")
    func recallPolicyIsNarrowedByTheAuthorityOnBothPaths() async throws {
        let granted = FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .exportableOnly)
        let outcomes = try await runBothPaths(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string("11111111-2222-3333-4444-555555555555")]),
            compatibility: FirstPartyInProcessProvider.compatibility,
            authority: FixedAuthority(policy: granted))

        // The owner's policy is `.noGrant`; `restricted(by:)` takes the
        // authority's policy for an unrestricted session.
        let expected = FirstPartyRecallPolicy.noGrant.restricted(by: granted)
        #expect(expected == FirstPartyRecallPolicy(maximumSensitivity: .secret, exportability: .exportableOnly))
        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.daemonCalls.map(\.recallPolicy) == [expected])
        #expect(outcomes.entryCalls.map(\.recallPolicy) == [expected])
        #expect(outcomes.entryCalls.map(\.estateIdentifier) == [outcomes.estateIdentifier],
                "the minted owner context names the session's estate")
    }

    @Test("the default authority leaves the owner at the no-grant policy on both paths")
    func defaultAuthorityDoesNotWidenTheOwner() async throws {
        let outcomes = try await runBothPaths(
            name: "moot_memory_get",
            arguments: .object(["memory_id": .string("11111111-2222-3333-4444-555555555555")]),
            compatibility: FirstPartyInProcessProvider.compatibility)

        #expect(outcomes.daemonCalls.map(\.recallPolicy) == [FirstPartyRecallPolicy.noGrant])
        #expect(outcomes.entryCalls.map(\.recallPolicy) == [FirstPartyRecallPolicy.noGrant])
        #expect(outcomes.daemon == outcomes.entry)
    }

    // MARK: - Name ownership

    @Test("a name the provider does not own is methodNotFound on both paths")
    func unknownToolNameIsMethodNotFoundOnBothPaths() async throws {
        let name = "moot_not_a_provider_tool"
        let outcomes = try await runBothPaths(
            name: name,
            arguments: .object([:]),
            compatibility: FirstPartyInProcessProvider.compatibility)

        let expected = JSONRPCError(
            code: JSONRPCErrorCode.methodNotFound,
            message: "Method not found: \(name)")
        #expect(outcomes.daemon == outcomes.entry)
        #expect(outcomes.entry == .refused(expected))
        #expect(outcomes.entryCalls.isEmpty)
    }

    // MARK: - Shared gate

    @Test("the shared admission gate refuses a nil compatibility record before the provider is called")
    func admissionRefusesNilCompatibilityDirectly() async throws {
        let estate = try await makeEstateSession()
        let context = FirstPartyProviderCallContext(
            authenticated: makeOwnerRequest(),
            identity: makeIdentity(estate: estate))
        let provider = RecordingProvider()

        do {
            _ = try await FirstPartyProviderAdmission.dispatch(
                name: "moot_file_memory",
                arguments: captureArguments,
                compatibility: nil,
                verifiedContext: context,
                provider: provider,
                recallPolicyAuthority: FirstPartyNoGrantRecallPolicyAuthority())
            Issue.record("a nil compatibility record must be refused by the shared gate")
        } catch let error as JSONRPCError {
            #expect(error == stableRefusal)
        }
        #expect(await provider.calls.isEmpty, "the shared gate must refuse before dispatch")
    }
}
