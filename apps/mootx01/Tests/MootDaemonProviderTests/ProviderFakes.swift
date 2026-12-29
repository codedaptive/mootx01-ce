import Foundation
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Test support: counting adversarial fakes
//
// The counting fakes here (CountingKeychain, CountingEstate) record every
// invocation; FakeReadback and FakeResolver return fixed values and do not
// count. The central negative claims — "the race
// loser invokes zero Keychain/estate/bind/publish callbacks", "no handover
// callback occurs out of order", "rotation revokes before republish" — are
// only provable by fakes that record every invocation in one shared, ordered
// event log. Silence in the log is the evidence.

// MARK: Injected authority fakes

/// Fixed readback.
struct FakeReadback: EntitlementReadback {
    let identity: SignedProcessIdentity
    func processIdentity() throws -> SignedProcessIdentity { identity }
}

/// Fixed-URL resolver (or nil to simulate resolution failure).
struct FakeResolver: ProviderRootResolving {
    let url: URL?
    func containerURL(forSecurityApplicationGroupIdentifier groupIdentifier: String) -> URL? { url }
}

/// An in-memory Keychain with scriptable faults, counting every call.
final class CountingKeychain: KeychainItemAuthority, @unchecked Sendable {
    private let lock = NSLock()
    let recorder: CallRecorder
    /// Pre-scripted read results, consumed in order; when exhausted, reads
    /// consult `stored`.
    private var scriptedReads: [KeychainReadResult]
    /// Scripted add status; nil means honest add into `stored`.
    private var scriptedAdd: KeychainWriteStatus?
    private(set) var stored: [UInt8]?
    /// When set, a successful honest add stores THESE bytes instead of the
    /// requested ones — the "disagreement" adversary.
    var corruptOnAdd: [UInt8]?

    init(recorder: CallRecorder, scriptedReads: [KeychainReadResult] = [], scriptedAdd: KeychainWriteStatus? = nil) {
        self.recorder = recorder
        self.scriptedReads = scriptedReads
        self.scriptedAdd = scriptedAdd
    }

    func copyItem(service: String, account: String, accessGroup: String) -> KeychainReadResult {
        recorder.record("keychain.copy service=\(service) account=\(account) group=\(accessGroup)")
        lock.lock()
        defer { lock.unlock() }
        if !scriptedReads.isEmpty { return scriptedReads.removeFirst() }
        if let stored { return .found(stored) }
        return .notFound
    }

    func addItem(service: String, account: String, accessGroup: String, data: [UInt8]) -> KeychainWriteStatus {
        recorder.record("keychain.add service=\(service) account=\(account) group=\(accessGroup) bytes=\(data.count)")
        lock.lock()
        defer { lock.unlock() }
        if let scriptedAdd { return scriptedAdd }
        if stored != nil { return .duplicate }
        stored = corruptOnAdd ?? data
        return .added
    }
}

/// A counting estate lifecycle fake.
final class CountingEstate: EstateLifecycleAuthority, @unchecked Sendable {
    let recorder: CallRecorder
    let proof: EstateReadyProof
    /// When set, `openEstate` throws it.
    let openFailure: DaemonProviderError?

    init(
        recorder: CallRecorder,
        proof: EstateReadyProof = EstateReadyProof(
            estateIdentifier: UUID(uuidString: "AAAAAAAA-0000-0000-0000-000000000001")!,
            schemaVersion: 12
        ),
        openFailure: DaemonProviderError? = nil
    ) {
        self.recorder = recorder
        self.proof = proof
        self.openFailure = openFailure
    }

    func stopWrites() async throws { recorder.record("estate.stopWrites") }
    func drain() async throws { recorder.record("estate.drain") }
    func checkpoint() async throws { recorder.record("estate.checkpoint") }
    func closeEstate() async throws { recorder.record("estate.close") }
    func openEstate() async throws -> EstateReadyProof {
        recorder.record("estate.open")
        if let openFailure { throw openFailure }
        return proof
    }
}
