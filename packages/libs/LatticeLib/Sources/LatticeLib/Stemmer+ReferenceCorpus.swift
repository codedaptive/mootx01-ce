// Stemmer+ReferenceCorpus.swift
//
// The bundled Snowball conformance corpus (Stemmer.swift).

import Foundation

extension Stemmer {
    /// Bundled reference corpus for the Snowball English
    /// stemmer, exposed for the conformance test that
    /// verifies cross-port parity: the Swift output must match the
    /// port byte-for-byte.
    public static func bundledReferenceCorpus() -> Data? {
        guard let url = Bundle.module.url(
            forResource: "SnowballEnglish",
            withExtension: "json"
        ) else {
            return nil
        }
        return try? Data(contentsOf: url)
    }
}
