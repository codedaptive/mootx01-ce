// A native LLMLingua scorer's word scores for one block.

import Foundation

public struct LLMLinguaScoreResult: Sendable {
    public let packageID: String
    public let tokenizerID: String
    public let family: LLMLinguaTokenizerFamily
    public let words: [LLMLinguaWordScore]
    public init(packageID: String, tokenizerID: String, family: LLMLinguaTokenizerFamily, words: [LLMLinguaWordScore]) {
        self.packageID = packageID; self.tokenizerID = tokenizerID; self.family = family; self.words = words
    }
}
