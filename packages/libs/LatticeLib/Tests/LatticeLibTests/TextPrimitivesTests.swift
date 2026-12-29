// TextPrimitivesTests.swift
// Pins stemming, word boundaries and non-Latin case folding used by text lookup.

import Testing
import Foundation
@testable import LatticeLib

@Suite("Text primitives contract")
struct TextPrimitivesTests {
    private struct StemPair: Decodable {
        let input: String
        let expectedStem: String

        enum CodingKeys: String, CodingKey {
            case input
            case expectedStem = "expected_stem"
        }
    }

    private struct Corpus: Decodable {
        let schemaVersion: String
        let pairs: [StemPair]

        enum CodingKeys: String, CodingKey {
            case schemaVersion = "schema_version"
            case pairs
        }
    }

    // Rust twin: stemmer_conformance_snowball_corpus in rust/tests/fdc_conformance_test.rs.
    @Test("stemmer matches the Snowball corpus")
    func stemmerConformanceSnowballCorpus() throws {
        let data = try #require(Stemmer.bundledReferenceCorpus())
        let corpus = try JSONDecoder().decode(Corpus.self, from: data)
        #expect(corpus.schemaVersion == "1")
        #expect(!corpus.pairs.isEmpty)
        let failures = corpus.pairs.compactMap { pair -> String? in
            let actual = Stemmer.stem(pair.input)
            return actual.utf8.elementsEqual(pair.expectedStem.utf8) ? nil : "\(pair.input): expected \(pair.expectedStem), got \(actual)"
        }
        #expect(failures.isEmpty, "Snowball failures: \(failures.joined(separator: "; "))")
    }

    // Rust twin: empty_unchanged in rust/src/stemmer.rs.
    @Test("stemming empty input leaves it unchanged")
    func emptyUnchanged() {
        #expect(Stemmer.stem("") == "")
    }

    // Rust twin: stem_is_deterministic in rust/src/stemmer.rs.
    @Test("stemming is deterministic")
    func stemIsDeterministic() {
        let first = Stemmer.stem("running")
        let second = Stemmer.stem("running")
        #expect(first == second)
        #expect(first == "run")
    }

    // Rust twin: empty_input in rust/src/tokenizer.rs.
    @Test("empty input has no tokens")
    func emptyInput() {
        #expect(Tokenizer.tokenize("").isEmpty)
    }

    // Rust twin: splits_on_whitespace in rust/src/tokenizer.rs.
    @Test("whitespace separates words")
    func splitsOnWhitespace() {
        #expect(Tokenizer.tokenize("organic chemistry research") == ["organic", "chemistry", "research"])
    }

    // Rust twin: drops_punctuation in rust/src/tokenizer.rs.
    @Test("punctuation is dropped")
    func dropsPunctuation() {
        #expect(Tokenizer.tokenize("Hello, world! How are you?") == ["Hello", "world", "How", "are", "you"])
    }

    // Rust twin: multi_script_handled in rust/src/tokenizer.rs.
    @Test("multiple scripts are tokenized")
    func multiScriptHandled() {
        #expect(Tokenizer.tokenize("Hello, мир!") == ["Hello", "мир"])
    }

    // Rust twin: tokenize_is_deterministic in rust/src/tokenizer.rs.
    @Test("tokenization is deterministic")
    func tokenizeIsDeterministic() {
        let first = Tokenizer.tokenize("the quick brown fox")
        let second = Tokenizer.tokenize("the quick brown fox")
        #expect(first == second)
        #expect(first == ["the", "quick", "brown", "fox"])
    }

    // Rust twin: normalize_folds_non_latin_case in rust/tests/text_primitives_test.rs.
    @Test("normalization folds non-Latin case")
    func normalizeFoldsNonLatinCase() {
        #expect(Normalizer.normalize("МИР") == "мир")
    }
}
