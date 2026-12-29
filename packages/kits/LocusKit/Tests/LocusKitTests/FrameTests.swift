import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit

@Suite("Frame init and Filter expression tests", .scratchDirectory)
struct FrameTests {

    @Test("CaptureFrame init sets every supplied field")
    func captureFrameInit_setsAllFields() {
        let lineage = UUID()
        let anchor = LatticeAnchor(udcCode: "547")
        let frame = CaptureFrame(
            content: "hello",
            channel: .voiced,
            room: "r1",
            latticeAnchor: anchor,
            addedBy: "agent-A",
            embeddingModelID: "minilm-v6",
            sensitivity: .elevated,
            kind: .code,
            lineageID: lineage
        )
        #expect(frame.content == "hello")
        #expect(frame.channel == .voiced)
        #expect(frame.room == "r1")
        #expect(frame.latticeAnchor == anchor)
        #expect(frame.addedBy == "agent-A")
        #expect(frame.embeddingModelID == "minilm-v6")
        #expect(frame.sensitivity == .elevated)
        #expect(frame.kind == .code)
        #expect(frame.lineageID == lineage)
    }

    @Test("CaptureFrame defaults: sensitivity .normal, kind .prose, lineageID nil")
    func captureFrameInit_defaults() {
        let frame = CaptureFrame(
            content: "x",
            channel: .typed,
            room: "r1",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "a",
            embeddingModelID: "m"
        )
        #expect(frame.sensitivity == .normal)
        #expect(frame.kind == .prose)
        #expect(frame.lineageID == nil)
    }

    @Test("RecallFrame init with single filter")
    func recallFrameInit_withSingleFilter() {
        let frame = RecallFrame(filterChain: [.currentlyBelieve])
        #expect(frame.filterChain.count == 1)
    }

    @Test("RecallFrame defaults: hydrationLevel .structured, limit nil, ordering .byEventTimeDesc, asOf nil")
    func recallFrameInit_defaults() {
        let frame = RecallFrame(filterChain: [.currentlyBelieve])
        #expect(frame.hydrationLevel == .structured)
        #expect(frame.limit == nil)
        #expect(frame.ordering == .byEventTimeDesc)
        #expect(frame.asOf == nil)
    }

}
