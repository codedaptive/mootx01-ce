import Foundation

/// The Recall pane's decoded state, in the order the pane distinguishes them.
enum CommunityRecallOutcome: Equatable, Sendable {
    /// Nothing has been searched yet; the pane shows only the query controls.
    case idle
    /// Matching records, plus the verbatim reply for the labeled disclosure.
    case results([CommunityRecallResult], reply: String)
    /// The estate answered and zero records matched (R-C7's explicit state).
    case empty(reply: String)
    /// The reply carried no decodable structured block; the pane shows an
    /// honest explanation with the labeled verbatim reply.
    case unstructured(reply: String)
    /// The call failed; the pane states that and shows the labeled reply.
    case failed(reply: String)
}
