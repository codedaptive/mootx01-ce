// Peer suite for the Tokenizer protocol's default keywordTokens
// extension (Sources/CorpusKit/Tokenizer+Defaults.swift). DeterministicTokenizer
// does not override keywordTokens, so it exercises the default path:
// lowercase, keep alphabetic + ASCII digits, split on every other
// scalar. This is the surface BM25Index calls.

import Testing
import CorpusKit
import CorpusKitProviders

private func wholeStringReference(_ text: String) -> [[UInt8]] {
    var tokens: [[UInt8]] = []
    var current = ""
    for scalar in text.lowercased().unicodeScalars {
        if scalar.properties.isAlphabetic || (0x30...0x39).contains(scalar.value) {
            current.unicodeScalars.append(scalar.value == 0x03C2 ? "\u{03C3}" : scalar)
        } else if !current.isEmpty {
            tokens.append(Array(current.utf8))
            current = ""
        }
    }
    if !current.isEmpty { tokens.append(Array(current.utf8)) }
    return tokens
}

@Suite("Tokenizer.keywordTokens (default)")
struct TokenizerTests {

    let tokenizer = DeterministicTokenizer()

    /// INTERFACE:1555-1563; twin: deterministic_tokenizer_tests.rs:18-56.
    @Test func deterministicTokenIDsStayInVocabulary() {
        let ids = tokenizer.tokenize("apple banana cherry date elderberry")
        #expect(ids.count == 5)
        #expect(ids.allSatisfy { $0 >= 2 && $0 < tokenizer.vocabSize })
        #expect(ids == tokenizer.tokenize("apple banana cherry date elderberry"))
    }

    /// INTERFACE:1555-1563; twin: deterministic_tokenizer_tests.rs:45.
    @Test func deterministicTokenizerTruncatesToMaxTokens() {
        let limited = DeterministicTokenizer(vocabID: "test-v1", vocabSize: 30_522, maxTokens: 4)
        #expect(limited.tokenize("one two three four five six seven") == limited.tokenize("one two three four"))
        #expect(limited.tokenize("one two three four five six seven").count == 4)
    }

    /// INTERFACE:1555-1563; twin: deterministic_tokenizer_tests.rs:52.
    @Test func deterministicTokenizerEmptyInputYieldsPadToken() {
        #expect(tokenizer.tokenize("") == [tokenizer.padTokenID])
    }

    @Test func lowercasesAndSplitsOnPunctuation() {
        #expect(tokenizer.keywordTokens("Hello, World!") == ["hello", "world"])
    }

    @Test func keepsAlphanumericRuns() {
        #expect(tokenizer.keywordTokens("abc123 def456") == ["abc123", "def456"])
    }

    @Test func collapsesRepeatedSeparators() {
        #expect(tokenizer.keywordTokens("  the   quick\t\nbrown  ") == ["the", "quick", "brown"])
    }

    @Test func emptyStringProducesNoTokens() {
        #expect(tokenizer.keywordTokens("").isEmpty)
    }

    @Test func punctuationOnlyProducesNoTokens() {
        #expect(tokenizer.keywordTokens("!!! ... ???").isEmpty)
    }

    @Test func lowercasesGreekSigmaWithoutContext() {
        #expect(tokenizer.keywordTokens("embeddings from U·Σ") ==
            ["embeddings", "from", "u", "σ"])
    }

    @Test func finalSigmaFoldsToMedialSigmaCrossPort() {
        let tokens = defaultKeywordTokens("ΟΔΥΣΣΕΥΣ and ς alone")
        #expect(tokens == ["οδυσσευσ", "and", "σ", "alone"])
        #expect(tokens[0].utf8.map { $0 } ==
            [0xCE, 0xBF, 0xCE, 0xB4, 0xCF, 0x85, 0xCF, 0x83,
             0xCF, 0x83, 0xCE, 0xB5, 0xCF, 0x85, 0xCF, 0x83])
    }

    /// Rust twin: rust/src/tokenizer/tests.rs `per_char_scan_matches_whole_string_lowering`.
    @Test func perScalarScanMatchesWholeStringLowering() {
        let pieces = [
            "", "a", "Z", "9", " ", "-", "\u{0130}", "\u{03A3}\u{0391}\u{03A3}",
            "\u{03A3}", "\u{03C2}", "\u{03C3}", "\u{1E9E}", "\u{212A}",
            "\u{03A9}", "\u{00E9}", "e\u{0301}", "\u{0939}\u{093F}",
            "\u{0663}", "\u{1F44D}", "\u{200D}", "\u{01C4}", "\u{FB03}",
            "\u{0390}", "\u{216B}",
        ]
        for a in pieces {
            for b in pieces {
                for c in pieces {
                    let text = a + b + c
                    let actual = defaultKeywordTokens(text).map { Array($0.utf8) }
                    let expected = wholeStringReference(text)
                    #expect(actual == expected, "Input UTF-8: \(Array(text.utf8))")
                }
            }
        }
    }

    @Test func exposesProtocolVocabularySurface() {
        // The protocol requirements DeterministicTokenizer satisfies.
        #expect(tokenizer.vocabID == "deterministic-v1")
        #expect(tokenizer.maxTokens == 128)
        #expect(tokenizer.padTokenID == 0)
        #expect(tokenizer.unknownTokenID == 1)
    }
}
