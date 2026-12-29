import Testing
import ContextDistillLib
@testable import AriaMCP

@Test func recallWholeDocumentMatchesOriginalRecipeAboveOldByteCap() {
    let source = "# Notes\n\n```text\n" + String(repeating: "entry ", count: 6000) + "\n```\n\nKeep this qualification.\n"
    #expect(source.utf8.count > 32768)
    let limits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)
    let expected = ContextDistiller(referenceExpansionLimits: limits).distill(DistillationInput(original: source), converter: .intentSpanV23Attributed)
    #expect(RecallDistillation.render(source, limits: limits) == expected.aiText)
}

@Test func recallFragmentedInputReturnsExactOriginal() {
    let source = "\n  " + (0..<1501).map { "- Item \($0)." }.joined(separator: "\n") + "\n  "
    #expect(RecallDistillation.render(source, limits: .init(maxBytes: 8_388_608, maxRatio: 64)) == source)
}

@Test func intentSpanRenderIgnoresReferenceExpansionLimits() {
    let wholeDocument = "# Notes\n\n```text\n" + String(repeating: "entry ", count: 6000) + "\n```\n\nKeep this qualification.\n"
    let fragmented = "\n  " + (0..<1501).map { "- Item \($0)." }.joined(separator: "\n") + "\n  "
    let tight = ReferenceExpansionLimits(maxBytes: 1, maxRatio: 1)
    let defaults = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)
    for source in [wholeDocument, fragmented] {
        #expect(RecallDistillation.render(source, limits: tight)
            == RecallDistillation.render(source, limits: defaults))
    }
}
