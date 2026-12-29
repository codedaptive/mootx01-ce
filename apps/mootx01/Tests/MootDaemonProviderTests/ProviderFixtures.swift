import Foundation
import AriaMCP
@testable import MootDaemonProvider

// MARK: Filesystem scratch

/// A fresh scratch directory per test, removed on deinit.
final class ScratchDirectory: @unchecked Sendable {
    let url: URL

    init() {
        url = FileManager.default.temporaryDirectory
            .appendingPathComponent("macd2c1-tests-\(UUID().uuidString)", isDirectory: true)
        try? FileManager.default.createDirectory(at: url, withIntermediateDirectories: true, attributes: [.posixPermissions: 0o700])
    }

    deinit {
        // Restore permissive modes first so removal cannot be blocked by a
        // test that deliberately broke permissions.
        if let enumerator = FileManager.default.enumerator(at: url, includingPropertiesForKeys: nil) {
            for case let item as URL in enumerator {
                try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: item.path)
            }
        }
        try? FileManager.default.removeItem(at: url)
    }
}

// MARK: Provider assembly

/// Everything a `DaemonProvider` needs, assembled around one recorder and one
/// scratch container so tests can race two providers on one root.
struct ProviderHarness {
    let recorder: CallRecorder
    let scratch: ScratchDirectory
    let clock: FixedClock
    let random: SeededRandom
    let keychain: CountingKeychain
    let estate: CountingEstate
    let bind: CountingBind
    let sessions: CountingSessions
    let configuration: DaemonProviderConfiguration
    let provider: DaemonProvider

    init(
        scratch: ScratchDirectory = ScratchDirectory(),
        recorder: CallRecorder = CallRecorder(),
        identity: SignedProcessIdentity = eligibleIdentity(),
        instance: UUID = UUID(),
        resolverURL: URL? = nil,
        keychain: CountingKeychain? = nil,
        estate: CountingEstate? = nil,
        bind: CountingBind? = nil
    ) {
        self.recorder = recorder
        self.scratch = scratch
        self.clock = FixedClock()
        self.random = SeededRandom()
        self.keychain = keychain ?? CountingKeychain(recorder: recorder)
        self.estate = estate ?? CountingEstate(recorder: recorder)
        self.bind = bind ?? CountingBind(recorder: recorder)
        self.sessions = CountingSessions(recorder: recorder)
        self.configuration = DaemonProviderConfiguration(
            instanceIdentifier: instance,
            binaryVersion: "1.0.18",
            capabilities: ["authenticated-first-party", "resident-estate", "tool-surface"]
        )
        self.provider = DaemonProvider(
            configuration: configuration,
            readback: FakeReadback(identity: identity),
            resolver: FakeResolver(url: resolverURL ?? scratch.url),
            keychain: self.keychain,
            estate: self.estate,
            bind: self.bind,
            sessions: self.sessions,
            clock: clock.closure,
            randomBytes: random.closure
        )
    }

    /// Count of side-effect callbacks the race rule forbids for a loser:
    /// Keychain, estate, bind, and session activity.
    var sideEffectCallbackCount: Int {
        recorder.count(prefix: "keychain.") + recorder.count(prefix: "estate.")
            + recorder.count(prefix: "bind.") + recorder.count(prefix: "sessions.")
    }
}
