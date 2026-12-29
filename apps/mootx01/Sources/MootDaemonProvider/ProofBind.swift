import Foundation

/// Proof bind authority: counts and reports the contracted readback WITHOUT
/// binding — the race proof is about the LOCK; a real bind belongs to the
/// resident service, and a proof that bound port 4242 would collide
/// with any genuinely running daemon on the machine.
struct ProofBind: BindAuthority {
    let recorder: ProofCallRecorder
    func bindLoopback() async throws -> BindProof {
        recorder.record("bind.loopback")
        return BindProof(host: "127.0.0.1", port: 4242)
    }
}
