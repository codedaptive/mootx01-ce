import Testing
@testable import ContextDistillLib

@Test func distillPreservesNormalContent() {
    let source = "My favorite color is blue."
    let output = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
        .distill(DistillationInput(original: source), converter: .completeFormV6)
    #expect(output.aiText == source)
    #expect(output.compactCore == source)
}

@Test func distillPreservesStopwords() {
    let source = "the a an really"
    let output = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
        .distill(DistillationInput(original: source), converter: .completeFormV6)
    #expect(output.aiText == source)
    #expect(output.compactCore == source)
}

@Test func completeDispatchKeepsAllSourceAndTrailer() {
    let source = "Nora may arrive Tuesday, unless the train is cancelled.\nDo not remove the 12 boxes."
    let output = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)).distill(
        DistillationInput(original: source, enrichmentTrailer: "trailer from original"),
        converter: .completeFormV6)
    #expect(output.compactCore == source)
    #expect(output.aiText == source + " trailer from original")
    #expect(output.converterID == "complete-form@complete-form-visible-v6")
    #expect(output.selectionDetails["complete"] as? Bool == true)
    #expect(output.selectionDetails["count_unit"] as? String == "tokens_estimate")
    #expect(output.selectedSourceSpans.count == 1)
    #expect(output.sourceSHA256 == "10a33c5147c87f4014daac06925a37648a12c289c3b2e6cac252d6f4237b5dde")
}

@Test func completeDispatchInvalidReservedTextFallsBackUnchanged() {
    let source = "Linked repeats show their original numeric link prefix before the reference; the reference still denotes the whole original entry.\nRepeated-text notation: [[TSREF:n DEFINE]] introduces one exact line; [[TSREF:n REPEAT]] repeats that complete line at its current position.\n[[TSREF:9 REPEAT]]\n"
    let output = ContextDistiller(referenceExpansionLimits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)).distill(DistillationInput(original: source), converter: .completeFormV6)
    #expect(output.aiText == source)
    #expect(output.selectionDetails["fallback_unchanged"] as? Bool == true)
}
