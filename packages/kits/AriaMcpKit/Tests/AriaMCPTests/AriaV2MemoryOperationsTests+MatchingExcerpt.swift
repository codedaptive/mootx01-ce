// AriaV2MemoryOperationsTests+MatchingExcerpt.swift: the matchingExcerpt suite: the search row shows the passage that matched.
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

@Suite("matchingExcerpt: the search row shows the passage that matched")
struct AriaV2MatchingExcerptTests {
    @Test("windows on the matched passage, head when nothing matches, byte-identical rules to the Rust twin")
    func windowsOnTheMatch() {
        let head = String(repeating: "user: I've been meaning to start a small herb garden in my kitchen window. ", count: 12)
        let content = head + "user: my favorite rice is Japanese short-grain rice, by the way. " + String(repeating: "assistant: noted. ", count: 40)
        let excerpt = AriaV2Envelope.matchingExcerpt(content, query: "What type of rice is my favorite?")
        #expect(excerpt.unicodeScalars.count == AriaV2Envelope.compactTextScalarLimit)
        #expect(excerpt.hasPrefix("\u{2026}"))
        #expect(excerpt.contains("Japanese short-grain rice"))
        #expect(AriaV2Envelope.matchingExcerpt(content, query: "zebra").hasPrefix("user: I've been"))
        #expect(AriaV2Envelope.matchingExcerpt(content, query: nil).hasPrefix("user: I've been"))
        #expect(AriaV2Envelope.matchingExcerpt("short", query: "short") == "short")
        let front = "Japanese short-grain rice is my favorite. " + String(repeating: "x ", count: 400)
        let e = AriaV2Envelope.matchingExcerpt(front, query: "favorite rice")
        #expect(e.hasPrefix("Japanese"))
        #expect(e.unicodeScalars.count == AriaV2Envelope.compactTextScalarLimit)
    }
}
