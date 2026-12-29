// QueryProofGroundingTokenTests+ReceiverAgreement.swift
// Estate.queryFacts shows the facts the Rust receiver accepts, hides the ones it refuses, and compares evidence as bytes.
import Foundation
import Testing
@testable import LocusKit

extension QueryProofGroundingTokenTests {
    /// Facts the Rust receiver accepts that a Foundation-token, `String ==` copy
    /// would hide. Each case also asserts the Foundation behaviour that would hide it.
    @Test func factsTheReceiverAcceptsAreVisible() async throws {
        // NFD `é`: U+0301 is a combining mark, which Rust's tokens split on and
        // `CharacterSet.alphanumerics` holds, so a Foundation copy reads the token
        // `cafe\u{301}` and the object `cafe` is not grounded.
        #expect(CharacterSet.alphanumerics.contains("\u{301}"))
        let nfdQuote = "Ada likes cafe\u{301} au lait."
        // Final sigma: Rust lowercases `ΟΔΟΣ` to `οδος` with U+03C2, which a
        // lowercase object spells the same; `String.lowercased()` gives U+03C3.
        let sigmaQuote = "Η ΟΔΟΣ είναι κλειστή."
        let finalSigmaObject = "\u{3BF}\u{3B4}\u{3BF}\u{3C2}"
        #expect(!"ΟΔΟΣ".lowercased().utf8.elementsEqual(finalSigmaObject.utf8))
        // NFC and NFD spellings of one quote in one source: the byte search
        // finds the NFD quote once, while Foundation's default search matches
        // the NFC line too, so a Foundation search sees two hits and builds no proof.
        let twoSpellings = "assistant: Try caf\u{E9} now.\nTry cafe\u{301} now."
        let nfdLine = "Try cafe\u{301} now."
        #expect(twoSpellings.range(of: nfdLine)?.lowerBound != twoSpellings.range(of: nfdLine, options: .literal)?.lowerBound)
        let cases = [
            Case(name: "nfd-token", source: "assistant: " + nfdQuote, quote: nfdQuote, speaker: "assistant",
                 subject: "assistant", object: "cafe", attribution: nil),
            Case(name: "final-sigma", source: "assistant: " + sigmaQuote, quote: sigmaQuote, speaker: "assistant",
                 subject: "assistant", object: finalSigmaObject, attribution: nil),
            Case(name: "nfc-nfd-quote", source: twoSpellings, quote: nfdLine, speaker: "assistant",
                 subject: "assistant", object: "now", attribution: "assistant"),
        ]
        #expect(try await visibleFactIDs(cases) == ["query-proof-0", "query-proof-1", "query-proof-2"])
    }

    /// Facts the Rust receiver refuses are not shown by a query either: a
    /// subject of Unicode White_Space only (Rust `trim().is_empty()`, not
    /// `isEmpty`), and an attribution that is only canonically
    /// equivalent to the speaker (NFD against an NFC header; `String ==`
    /// calls them equal). The control case is the same fact correctly spelled.
    /// (A header label must be letters, so the source header is NFC: U+0301 is
    /// not Alphabetic.)
    @Test func factsTheReceiverRefusesStayHidden() async throws {
        let quote = "Je pr\u{E9}f\u{E8}re le th\u{E9}."
        let nfcSpeaker = "Z\u{E9}lie"
        let nfdSpeaker = "Ze\u{301}lie"
        #expect(nfdSpeaker == nfcSpeaker)
        let cases = [
            Case(name: "control", source: nfcSpeaker + " : " + quote, quote: quote, speaker: nfcSpeaker,
                 subject: nfcSpeaker, object: "th\u{E9}", attribution: nfcSpeaker),
            Case(name: "blank-subject", source: nfcSpeaker + " : " + quote, quote: quote, speaker: nfcSpeaker,
                 subject: "\u{3000}", object: "th\u{E9}", attribution: nil),
            Case(name: "nfd-attribution", source: nfcSpeaker + " : " + quote, quote: quote, speaker: nfcSpeaker,
                 subject: nfcSpeaker, object: "th\u{E9}", attribution: nfdSpeaker),
        ]
        #expect(try await visibleFactIDs(cases) == ["query-proof-0"])
    }

    /// `evidenceAvailable` compares the stored quote with the source excerpt
    /// as UTF-8 bytes, as Rust's `evidence_is_exact` does: a quote stored in
    /// NFC over an NFD excerpt is not available, where `String ==` would call
    /// the two equal. The control stores the excerpt's own bytes.
    @Test func evidenceAvailableComparesBytes() async throws {
        let nfdLine = "Ada drinks cafe\u{301}."
        let nfcLine = "Ada drinks caf\u{E9}."
        #expect(nfdLine == nfcLine)
        let cases = [
            Case(name: "nfd-quote", source: "assistant: " + nfdLine, quote: nfdLine, speaker: "assistant",
                 subject: "Ada", object: "cafe", attribution: nil, withProof: false),
            Case(name: "nfc-quote", source: "assistant: " + nfdLine, quote: nfcLine, speaker: "assistant",
                 subject: "Ada", object: "cafe", attribution: nil, withProof: false, spanText: nfdLine),
        ]
        #expect(try await queriedEvidence(cases) == ["query-proof-0": true, "query-proof-1": false])
    }

    /// A colon followed by a combining mark ends the header, as Rust finds it,
    /// so the proof is built and the fact is visible to a query. A `Character`
    /// search finds no `:` here (asserted below), so it would build no proof.
    @Test func aColonBeforeACombiningMarkEndsTheHeader() async throws {
        let source = "Alice:\u{301} hello world"
        #expect(source.firstIndex(of: ":") == nil)
        let cases = [Case(name: "colon-mark", source: source, quote: "hello world", speaker: "Alice",
                          subject: "Alice", object: "hello", attribution: "Alice")]
        #expect(try await visibleFactIDs(cases) == ["query-proof-0"])
    }
}
