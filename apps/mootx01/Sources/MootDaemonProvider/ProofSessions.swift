import Foundation

/// Proof session authority: counts.
struct ProofSessions: SessionRevocationAuthority {
    let recorder: ProofCallRecorder
    func revokeAllSessions() async { recorder.record("sessions.revokeAll") }
}
