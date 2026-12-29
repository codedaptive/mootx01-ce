// LexiconBuilder+Inputs.swift
//
// The source paths `LexiconBuilder.build` reads.

import Foundation

extension LexiconBuilder {
    public struct Inputs: Sendable {
        /// Path to the WordNet `dict/` directory (contains `index.noun`,
        /// `index.verb`, `index.adj`, `index.adv`).
        public let wordNetDictDir: String
        /// Path to the Wikidata P8814 extraction TSV (columns:
        /// item, wn, label, alias — as emitted by the seed query).
        public let wikidataTSV: String
        public let version: String
        public let language: String
        public init(wordNetDictDir: String, wikidataTSV: String, version: String, language: String = "en") {
            self.wordNetDictDir = wordNetDictDir
            self.wikidataTSV = wikidataTSV
            self.version = version
            self.language = language
        }
    }
}
