import Foundation

public struct WingExpandedQuery: Sendable, Equatable {
    public let text: String
    public let addedTerms: [String]
    public let generation: String?
    public init(text: String, addedTerms: [String], generation: String?) {
        self.text = text; self.addedTerms = addedTerms; self.generation = generation
    }
}
