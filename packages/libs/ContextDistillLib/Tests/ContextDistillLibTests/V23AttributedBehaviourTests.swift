import Testing
@testable import ContextDistillLib

@Test func v23DetectorIsFenceAware() {
    let outsidePeers = [
        "Alice: one", "Bob: two", "Alice: three", "Bob: four", "Alice: five", "Bob: six",
        "```", "Carol: fenced example", "Date: 2026-09-02", "```",
    ].joined(separator: "\n")
    #expect(distillV23(outsidePeers).selectionDetails["mode"] as? String == "peer-dialogue")

    let fencedOnly = [
        "```", "Alice: one", "Bob: two", "Alice: three", "Bob: four", "Alice: five", "Bob: six",
        "```", "ordinary prose",
    ].joined(separator: "\n")
    #expect(distillV23(fencedOnly).selectionDetails["mode"] as? String != "peer-dialogue")
}

@Test func documentExchangePrecedesPeerDetection() {
    let payload = String(repeating: [
        "Alice: source fact one. ", "Bob: source fact two. ", "Alice: source fact three. ",
        "Bob: source fact four. ", "Alice: source fact five. ", "Bob: source fact six. ",
    ].joined(), count: 8)
    let source = "User: Review this supplied document.\n\(payload)\nAssistant: The generated transform is omitted."
    let result = distillV23(source)
    #expect(result.selectionDetails["mode"] as? String == "document-exchange")
    #expect(result.selectionDetails["rendering"] as? String == "source-exact")
}

@Test func peerNonwhitespaceGapWithinOneTurnRendersAsOneSpace() {
    let source = "Alice: Keep one. omit me Keep two."
    let atoms = [
        IntentAtom(atomID: 0, start: 0, end: 7, text: "Alice: ", kind: "peer-speaker-prefix", speaker: "alice"),
        IntentAtom(atomID: 1, start: 7, end: 16, text: "Keep one.", kind: "peer-sentence-or-entry", speaker: "alice", dependencies: [0]),
        IntentAtom(atomID: 2, start: 25, end: 34, text: "Keep two.", kind: "peer-sentence-or-entry", speaker: "alice", dependencies: [0]),
    ]
    let (rendered, _) = renderExact(scalars: Array(source.unicodeScalars), atoms: atoms, selected: [0, 1, 2], hardIDs: [])
    #expect(rendered == "Alice: Keep one. Keep two.")
}
