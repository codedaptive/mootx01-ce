import Testing
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension TopologyChangeSignatureTests {
    enum SignatureEstateState: String, CaseIterable {
        case quiesced, draining, closed
    }

    @Test("signature respects estate state", arguments: SignatureEstateState.allCases)
    func signatureRespectsEstateState(_ state: SignatureEstateState) async throws {
        let (kit, handle) = try await openEstate(owner: "signature-\(state.rawValue)")
        switch state {
        case .quiesced:
            try await kit.quiesce(handle)
        case .draining:
            await kit.forceMountState(.draining, for: handle)
        case .closed:
            try await kit.close(handle)
        }

        if state == .closed {
            #expect(try await kit.topologyChangeSignature(for: handle) == "0,0,0,0,0,0,0,0,0,0,0")
        } else {
            await #expect(throws: GeniusLocusKitError.estateQuiesced(estateUUID: handle.estateUUID)) {
                try await kit.topologyChangeSignature(for: handle)
            }
            try await kit.close(handle)
        }
    }
}
