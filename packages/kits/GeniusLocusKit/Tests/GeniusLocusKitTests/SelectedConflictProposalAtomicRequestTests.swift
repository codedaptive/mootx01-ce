// Tests SelectedConflictProposal+AtomicRequest.swift.
import Testing
import LocusKit
@testable import GeniusLocusKit

@Suite
struct SelectedConflictProposalAtomicRequestTests {
    private var selection: SelectedConflictProposal {
        SelectedConflictProposal(
            sourceDrawerID: "src-1", targetDrawerID: "tgt-2", pairKey: "src-1||tgt-2",
            tier: 2, renewalIdentity: "renew-r", label: "label-l", replayIdentity: "replay-p",
            sourceDigest: "digest-s", evidenceDigest: "digest-e")
    }

    @Test
    func carriesEveryFieldUnchanged() {
        let request = selection.atomicRequest
        #expect(request.sourceDrawerID == "src-1")
        #expect(request.targetDrawerID == "tgt-2")
        #expect(request.pairKey == "src-1||tgt-2")
        #expect(request.tier == 2)
        #expect(request.renewalIdentity == "renew-r")
        #expect(request.label == "label-l")
        #expect(request.replayIdentity == "replay-p")
        #expect(request.sourceDigest == "digest-s")
        #expect(request.evidenceDigest == "digest-e")
    }

    @Test
    func declineSuppressesUsesTheDeclineMatrix() {
        let request = selection.atomicRequest
        #expect(request.declineSuppresses(2, "renew-r", [(tier: 1, label: "other")]) == true)
        #expect(request.declineSuppresses(2, "renew-r", [(tier: 2, label: "renew-r")]) == true)
        #expect(request.declineSuppresses(2, "renew-r", [(tier: 2, label: "renew-r v2")]) == true)
        #expect(request.declineSuppresses(2, "renew-r", [(tier: 2, label: "renew-rx")]) == false)
        #expect(request.declineSuppresses(2, "renew-r", [(tier: 3, label: "renew-r")]) == false)
        #expect(request.declineSuppresses(2, "renew-r", [(tier: nil, label: "renew-r")]) == false)
        #expect(request.declineSuppresses(2, "renew-r", []) == false)
        #expect(request.declineSuppresses(2, "other-renew", [(tier: 2, label: "other-renew")]) == true)
        #expect(request.declineSuppresses(1, "renew-r", [(tier: 2, label: "renew-r")]) == false)
    }
}
