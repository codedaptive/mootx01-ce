import Foundation
import AriaMCP
@testable import MootDaemonProvider

// MARK: - Test support: counting adversarial fakes
//
// Every fake here COUNTS. The central negative claims — "the race
// loser invokes zero Keychain/estate/bind/publish callbacks", "no handover
// callback occurs out of order", "rotation revokes before republish" — are
// only provable by fakes that record every invocation in one shared, ordered
// event log. Silence in the log is the evidence.

// MARK: Injected authority fakes

/// A counting installer fake.
final class CountingInstaller: InstallerAuthority, @unchecked Sendable {
    let recorder: CallRecorder
    init(recorder: CallRecorder) { self.recorder = recorder }
    func prepareTargetDisabled() async throws { recorder.record("installer.prepareTargetDisabled") }
    func removeSource() async throws { recorder.record("installer.removeSource") }
    func rollbackToSource() async throws { recorder.record("installer.rollbackToSource") }
}

/// A counting process-exit fake; scriptable to report a still-running source.
final class CountingProcess: ProcessExitAuthority, @unchecked Sendable {
    let recorder: CallRecorder
    let sourceStillRunning: Bool
    init(recorder: CallRecorder, sourceStillRunning: Bool = false) {
        self.recorder = recorder
        self.sourceStillRunning = sourceStillRunning
    }
    func verifySourceExited() async throws {
        recorder.record("process.verifySourceExited")
        if sourceStillRunning { throw DaemonProviderError.handoverSequenceViolation(expected: .sourceExited, requested: .sourceExited) }
    }
    func verifyLockReleased() async throws { recorder.record("process.verifyLockReleased") }
}

/// A fixed source authenticator.
final class FakeSourceAuthentication: SourceAuthenticationAuthority, @unchecked Sendable {
    let recorder: CallRecorder
    let identity: SigningIdentityDescriptor
    init(recorder: CallRecorder, identity: SigningIdentityDescriptor = SigningIdentityDescriptor(
        teamIdentifier: testTeam, bundleIdentifier: "com.codedaptive.mootx01.source", signingClass: .developerID
    )) {
        self.recorder = recorder
        self.identity = identity
    }
    func authenticateSource() async throws -> SigningIdentityDescriptor {
        recorder.record("sourceAuth.authenticate")
        return identity
    }
}

/// A counting session-revocation fake.
final class CountingSessions: SessionRevocationAuthority, @unchecked Sendable {
    let recorder: CallRecorder
    init(recorder: CallRecorder) { self.recorder = recorder }
    func revokeAllSessions() async { recorder.record("sessions.revokeAll") }
}

/// A counting bind fake with a scriptable readback.
final class CountingBind: BindAuthority, @unchecked Sendable {
    let recorder: CallRecorder
    let proof: BindProof
    init(recorder: CallRecorder, proof: BindProof = BindProof(host: "127.0.0.1", port: 4242)) {
        self.recorder = recorder
        self.proof = proof
    }
    func bindLoopback() async throws -> BindProof {
        recorder.record("bind.loopback")
        return proof
    }
}
