import Foundation
import Testing
@testable import VaultKit
import VaultKitTestSupport

/// A step applied to a `ResidentReadTexts` after its setup, by name so table rows stay `Sendable`.
enum ReadTextsStep: String, Sendable, CaseIterable {
    case none, settleA, settleUnskippedC, forgetA, forgetB, clear

    func apply(to texts: inout ResidentReadTexts) {
        switch self {
        case .none: break
        case .settleA: texts.settle(["a.md"])
        case .settleUnskippedC: texts.settle(["c.md"])
        case .forgetA: texts.forget("a.md")
        case .forgetB: texts.forget("b.md")
        case .clear: texts.clear()
        }
    }
}

@Suite("ResidentReadTexts")
struct ResidentReadTextsTests {

    /// (text read, text written after the read, file, changed)
    @Test(arguments: [
        ("one", nil, "one", false),          // same text
        ("one", nil, "two", true),           // different text
        (nil, nil, nil, false),              // no text and no file
        (nil, nil, "one", true),             // no text but a file
        ("one", nil, nil, false),            // text but no file
        ("one", "two", "two", false),        // written text replaces the read
        ("one", "two", "one", true),         // written text, file still as read
    ] as [(String?, String?, String?, Bool)])
    func changedSinceRead(read: String?, written: String?, file: String?, changed: Bool) {
        let files = MemoryResidentVaultFiles()
        if let file { files.write(file, to: files.vaultURL.appendingPathComponent("a.md")) }
        var texts = ResidentReadTexts()
        if let read { texts.recordReads(["a.md": read]) }
        if let written { texts.wrote(path: "a.md", text: written) }
        #expect(texts.changedSinceRead(["a.md"], in: files) == (changed ? ["a.md"] : []))
    }

    /// (step applied after skipping a.md and b.md, a.md skipped, b.md skipped)
    @Test(arguments: [
        (ReadTextsStep.none, true, true),
        (.settleA, false, true),
        (.forgetB, true, false),
        (.clear, false, false),
        (.settleUnskippedC, true, true),
    ])
    func skipSettleForgetClear(step: ReadTextsStep, aSkipped: Bool, bSkipped: Bool) {
        var texts = ResidentReadTexts()
        texts.skip(["a.md", "b.md"])
        step.apply(to: &texts)
        #expect(texts.isSkipped("a.md") == aSkipped)
        #expect(texts.isSkipped("b.md") == bSkipped)
    }

    /// (step applied after writing a.md, a.md changed with its file still as written)
    @Test(arguments: [(ReadTextsStep.none, false), (.forgetA, true), (.clear, true)])
    func forgetAndClearDropTheKeptText(step: ReadTextsStep, changed: Bool) {
        let files = MemoryResidentVaultFiles()
        files.write("one", to: files.vaultURL.appendingPathComponent("a.md"))
        var texts = ResidentReadTexts()
        texts.wrote(path: "a.md", text: "one")
        step.apply(to: &texts)
        #expect(texts.changedSinceRead(["a.md"], in: files) == (changed ? ["a.md"] : []))
    }
}
