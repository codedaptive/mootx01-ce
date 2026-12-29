// FDCSemanticRanker+Metadata.swift
//
// The semantic ranker's metadata JSON (FDCSemanticRanker.swift).

import Foundation

extension FDCSemanticRanker {
    public struct Metadata: Decodable, Sendable {
        public let version: String
        public let featureSchema: String
        public let featureCount: Int
        public let codeCount: Int
        public let entryCount: Int
        public let codes: [String]
        public let norms: [Int]
        public let modelSHA256: String

        private enum CodingKeys: String, CodingKey {
            case version, codes, norms
            case featureSchema = "feature_schema"
            case featureCount = "feature_count"
            case codeCount = "code_count"
            case entryCount = "entry_count"
            case modelSHA256 = "model_sha256"
        }
    }
}
