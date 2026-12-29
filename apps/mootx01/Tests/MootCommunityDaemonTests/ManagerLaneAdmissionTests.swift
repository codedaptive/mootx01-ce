import Testing
@testable import MootCommunityDaemon

@Suite("ManagerLane listener admission")
struct ManagerLaneAdmissionTests {
    @Test func listenerAdmitsSixteenAndRefusesSeventeenth() {
        #expect(ManagerLaneListener.maximumConnections == 16)
        let admission = ManagerLaneAdmission(limit: ManagerLaneListener.maximumConnections)
        for _ in 0..<16 { #expect(admission.admit()) }
        #expect(!admission.admit())
    }

    @Test func releasingOneSlotAdmitsExactlyOne() {
        let admission = ManagerLaneAdmission(limit: ManagerLaneListener.maximumConnections)
        for _ in 0..<16 { #expect(admission.admit()) }
        admission.release()
        #expect(admission.admit())
        #expect(!admission.admit())
    }

    @Test func releasingAllAdmittedSlotsRestoresCapacity() {
        let admission = ManagerLaneAdmission(limit: ManagerLaneListener.maximumConnections)
        for _ in 0..<16 { #expect(admission.admit()) }
        for _ in 0..<16 { admission.release() }
        for _ in 0..<16 { #expect(admission.admit()) }
        #expect(!admission.admit())
    }
}
