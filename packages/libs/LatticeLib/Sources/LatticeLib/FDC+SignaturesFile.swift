// FDC+SignaturesFile.swift
//
// The decoded `FDCSignatures.json` (FDCRuntime.swift).

import Foundation

extension FDC {
    /// Decoded `FDCSignatures.json`. Internal so the build bench and the
    /// equivalence tests can feed the same flatten the runtime uses.
    struct SignaturesFile: Decodable {
        struct Entry: Decodable {
            let code: String
            let terms: [String]?
            let labelTerms: [String]?
            let aliasTerms: [String]?
            let titleTerms: [String]?
            let articleTerms: [String]?
            let ancestorTerms: [String]?

            private enum CodingKeys: String, CodingKey {
                case code, terms
                case labelTerms = "label_terms"
                case aliasTerms = "alias_terms"
                case titleTerms = "title_terms"
                case articleTerms = "article_terms"
                case ancestorTerms = "ancestor_terms"
            }
        }
        let version: String
        let codes: [Entry]
    }
}
