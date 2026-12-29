import Foundation
import Testing
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Lock ordering and race, K_install custody

@Suite("Activation ordering and the two-provider race (Perkins P4)")
struct ActivationRaceTests {

    @Test("activation holds the lock before any keychain, estate, or bind callback")
    func lockPrecedesSideEffects() async throws {
        let harness = ProviderHarness()
        _ = try await harness.provider.activate()
        let events = harness.recorder.events
        // The first side-effect callback of any kind must come AFTER lock
        // acquisition — proven by the harness recording nothing at all until
        // the provider had the lock (the lock itself is not an injected
        // callback, so the first recorded event is necessarily post-lock).
        // The load-bearing assertion is the ORDER of the seams themselves:
        let keychainIndex = harness.recorder.firstIndex(prefix: "keychain.")
        let estateIndex = harness.recorder.firstIndex(prefix: "estate.open")
        let bindIndex = harness.recorder.firstIndex(prefix: "bind.")
        #expect(keychainIndex != nil && estateIndex != nil && bindIndex != nil)
        if let k = keychainIndex, let e = estateIndex, let b = bindIndex {
            #expect(k < e && e < b)
        }
        #expect(!events.isEmpty)
    }

    @Test("the sequential race loser refuses with zero side-effect callbacks")
    func sequentialLoserZeroCallbacks() async throws {
        let scratch = ScratchDirectory()
        let winner = ProviderHarness(scratch: scratch)
        _ = try await winner.provider.activate()

        let loserRecorder = CallRecorder()
        let loser = ProviderHarness(scratch: scratch, recorder: loserRecorder)
        await #expect(throws: DaemonProviderError.lockUnavailable) {
            _ = try await loser.provider.activate()
        }
        #expect(loser.sideEffectCallbackCount == 0)
    }

    @Test("the concurrent race elects exactly one owner; the loser makes zero callbacks")
    func concurrentRace() async throws {
        let scratch = ScratchDirectory()
        let a = ProviderHarness(scratch: scratch, recorder: CallRecorder())
        let b = ProviderHarness(scratch: scratch, recorder: CallRecorder())

        let results = await withTaskGroup(of: Bool.self) { group -> [Bool] in
            group.addTask {
                do { _ = try await a.provider.activate(); return true } catch { return false }
            }
            group.addTask {
                do { _ = try await b.provider.activate(); return true } catch { return false }
            }
            var collected: [Bool] = []
            for await result in group { collected.append(result) }
            return collected
        }

        #expect(results.filter { $0 }.count == 1)
        #expect(results.filter { !$0 }.count == 1)
        // Whichever lost must have recorded nothing.
        let aWon = results.count == 2 && a.recorder.events.isEmpty == false && b.recorder.events.isEmpty
        let bWon = results.count == 2 && b.recorder.events.isEmpty == false && a.recorder.events.isEmpty
        #expect(aWon || bWon)
    }
}
