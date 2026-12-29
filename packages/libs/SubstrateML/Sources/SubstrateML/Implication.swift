// Implication.swift
//
// One sound implication of the Duquenne-Guigues basis; the overview is in ConceptImplications.swift.

import Foundation

// MARK: - Implication

/// One sound logical implication: if a row carries every attribute in
/// `premise`, it carries every attribute in `conclusion` as well.
///
/// The `premise` and `conclusion` are disjoint by construction:
/// `conclusion == closure(premise) \ premise` — the closure-minus-premise
/// delta. The union `premise ∪ conclusion` is a closed set (a formal
/// concept intent or union of concept intents) in the context.
///
/// This is a genuine logical implication — not a structural cover delta.
/// Every row in the context that satisfies the premise must satisfy the
/// conclusion, without exception.
public struct Implication: Hashable, Codable, Sendable {
    /// The premise attribute set. May be empty when the context closure of
    /// {} is non-empty (all attributes are globally present), in which case
    /// {} is a valid pseudo-intent and the implication {} → A is emitted.
    public let premise: Set<FormalAttribute>
    /// The conclusion: `closure(premise) \ premise`. Always non-empty
    /// (sets with closure equal to themselves are concepts, not pseudo-intents,
    /// and are not emitted as implications).
    public let conclusion: Set<FormalAttribute>

    /// Creates an implication with the given premise and conclusion.
    ///
    /// The caller is responsible for the invariant `premise ∩ conclusion == ∅`.
    /// The `ConceptImplications` engine enforces this by construction.
    public init(premise: Set<FormalAttribute>, conclusion: Set<FormalAttribute>) {
        self.premise = premise
        self.conclusion = conclusion
    }
}
