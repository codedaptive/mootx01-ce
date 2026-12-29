import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Eligibility, root injection, hygiene, self-report identity

@Suite("Root resolution is injected and exclusive (Perkins P2)")
struct RootResolutionTests {

    @Test("an unresolvable container refuses with zero side effects")
    func unresolvableRefuses() async throws {
        let scratch = ScratchDirectory()
        let harness = ProviderHarness(scratch: scratch, resolverURL: nil)
        // FakeResolver(nil) — but harness substitutes scratch when nil; build
        // a provider with an explicitly nil resolver instead.
        let recorder = CallRecorder()
        let provider = DaemonProvider(
            configuration: DaemonProviderConfiguration(
                instanceIdentifier: UUID(), binaryVersion: "1.0.18",
                capabilities: ["authenticated-first-party"]
            ),
            readback: FakeReadback(identity: eligibleIdentity()),
            resolver: FakeResolver(url: nil),
            keychain: CountingKeychain(recorder: recorder),
            estate: CountingEstate(recorder: recorder),
            bind: CountingBind(recorder: recorder),
            sessions: CountingSessions(recorder: recorder),
            clock: FixedClock().closure,
            randomBytes: SeededRandom().closure
        )
        await #expect(throws: DaemonProviderError.rootUnresolvable) {
            _ = try await provider.activate()
        }
        #expect(recorder.events.isEmpty)
        _ = harness // keep scratch alive to the end of the test
    }

    @Test("the layout nests every state file under the resolved container")
    func layoutUnderContainer() throws {
        let scratch = ScratchDirectory()
        let layout = try ProviderRootLayout.resolve(
            resolver: FakeResolver(url: scratch.url),
            groupIdentifier: ProviderEligibilityJudge.requiredAppGroup
        )
        #expect(layout.providerDirectory.path.hasPrefix(scratch.url.path))
        #expect(layout.lockFile.path.hasPrefix(layout.providerDirectory.path))
        #expect(layout.generationsFile.path.hasPrefix(layout.providerDirectory.path))
        #expect(layout.leaseJournal.path.hasPrefix(layout.providerDirectory.path))
        #expect(layout.descriptorFile.path.hasPrefix(scratch.url.path))
    }

    @Test("a proof context must be a UUID leaf name, never a path")
    func proofContextValidated() throws {
        let scratch = ScratchDirectory()
        // A path-shaped context is refused: argv may name a leaf, not a location.
        #expect(throws: DaemonProviderError.rootUnresolvable) {
            _ = try ProviderRootLayout.resolve(
                resolver: FakeResolver(url: scratch.url),
                groupIdentifier: ProviderEligibilityJudge.requiredAppGroup,
                proofContext: "../../etc"
            )
        }
        let context = UUID().uuidString
        let layout = try ProviderRootLayout.resolve(
            resolver: FakeResolver(url: scratch.url),
            groupIdentifier: ProviderEligibilityJudge.requiredAppGroup,
            proofContext: context
        )
        #expect(layout.providerDirectory.lastPathComponent == context)
        #expect(layout.providerDirectory.path.contains("/proof/"))
    }
}
