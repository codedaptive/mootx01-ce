import Foundation

/// Proof estate authority: counts, returns a fixed proof identity.
struct ProofEstate: EstateLifecycleAuthority {
    let recorder: ProofCallRecorder

    /// A fixed, documented proof-estate identity — obviously synthetic.
    static let proofEstate = UUID(uuidString: "F00FF00F-0000-4000-8000-000000000001")!

    func stopWrites() async throws { recorder.record("estate.stopWrites") }
    func drain() async throws { recorder.record("estate.drain") }
    func checkpoint() async throws { recorder.record("estate.checkpoint") }
    func closeEstate() async throws { recorder.record("estate.close") }
    func openEstate() async throws -> EstateReadyProof {
        recorder.record("estate.open")
        return EstateReadyProof(estateIdentifier: Self.proofEstate, schemaVersion: 1)
    }
}
