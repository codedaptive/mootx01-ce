// CorpusDefaultTokenizer.swift
//
// The `CorpusDefaultTokenizer` struct: the FNV-1a tokenizer behind the Corpus BM25 index.

import ConvergenceKit
import ConvergenceKitFederation
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import Synchronization
import QueueKit
import SubstrateLib
import SubstrateML
import SubstrateTypes
import SynapseKit

/// FNV-1a tokenizer used by the Corpus actor's BM25 index and as the
/// bridge tokenizer for named model cases.
///
/// Uses the same FNV-1a word-fold algorithm as `DeterministicTokenizer`
/// in CorpusKitProviders (FNV-1a 32-bit over UTF-8 bytes, folded into
/// [2, vocabSize)). Defined here because CorpusKitProviders depends on
/// CorpusKit — importing it from here would create a circular dependency.
// Internal (not private) so HybridRecall+Recall.swift can tokenise queries
// with the same vocabulary before calling InvertedIndexStore.topK(queryTerms:k:).
struct CorpusDefaultTokenizer: Tokenizer {
    let vocabID: String
    let maxTokens: Int
    let padTokenID: Int32 = 0
    let unknownTokenID: Int32 = 1
    private let vocabRange: UInt32   // vocabSize - 2; token ids live in [2, vocabSize)

    init(vocabID: String = "corpus-default-v1",
         maxTokens: Int = 128,
         vocabSize: UInt32 = 30522) {
        self.vocabID = vocabID
        self.maxTokens = maxTokens
        self.vocabRange = vocabSize - 2
    }

    func tokenize(_ text: String) -> [Int32] {
        keywordTokens(text).prefix(maxTokens).map { word in
            // FNV-1a 32-bit: fold each UTF-8 byte into [2, vocabSize).
            let h = word.utf8.reduce(UInt32(2_166_136_261)) { ($0 ^ UInt32($1)) &* 1_677_619 }
            return Int32(2 + Int(h % vocabRange))
        }
    }
}
