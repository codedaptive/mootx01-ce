import Testing
@testable import ContextDistillLib

@Test func structuralGateAdmitsLargeLowComplexitySource() {
    let source = "# Notes\n\n```text\n" + String(repeating: "entry ", count: 6000) + "\n```\n"
    let gated = intentSpan(source, trailer: "", peerDialogue: true, bounded: true)
    let original = intentSpan(source, trailer: "", peerDialogue: true)
    #expect(source.utf8.count > 32768)
    #expect(gated.selectionDetails["compression_skipped"] == nil)
    #expect(gated.core == original.core)
}

@Test func structuralGateAdmitsThresholdInclusive() {
    // Exactly 1,500 atoms: the admission boundary itself; fewer atoms cannot test it.
    let source = Array(repeating: "- Repeated fact.", count: 1500).joined(separator: "\n")
    #expect(intentAtoms(Array(source.unicodeScalars), peerDialogue: true).atoms.count == 1500)
    let result = intentSpan(source, trailer: "", peerDialogue: true, bounded: true)
    #expect(result.selectionDetails["compression_skipped"] == nil)
}

@Test func structuralGateRejectsOnlyAboveThresholdAndPreservesWhitespace() {
    let source = "\n  " + (0..<1501).map { "- Fact \($0)." }.joined(separator: "\n") + "\n  "
    let result = intentSpan(source, trailer: "", peerDialogue: true, bounded: true)
    #expect(result.core == source)
    #expect(result.selectionDetails["compression_skipped"] as? Bool == true)
    #expect(result.selectionDetails["unsafe_to_distill"] as? Bool == true)
    #expect(result.selectionDetails["atom_count"] as? Int == 1501)
    #expect(result.selectionDetails["atom_limit"] as? Int == 1500)
}

@Test func structuralGateDoesNotChangeOldWorkBudgetCase() {
    // The full 250-line old work-budget case: bounded and unbounded selection must give the same core.
    let source = (0..<250).map { "Unique item \($0) describes orchard storage." }.joined(separator: "\n")
    let gated = intentSpan(source, trailer: "", peerDialogue: true, bounded: true)
    let original = intentSpan(source, trailer: "", peerDialogue: true)
    #expect(gated.selectionDetails["compression_skipped"] == nil)
    #expect(gated.core == original.core)
}
