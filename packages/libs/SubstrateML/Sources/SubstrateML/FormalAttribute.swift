// FormalAttribute.swift
//
// Part of bounded Formal Concept Analysis; the overview is in FormalConceptAnalysis.swift.

import Foundation
import SubstrateTypes

/// One typed attribute in the formal context: a `(namespace, key,
/// value)` triple. `Comparable` is lexicographic over the three
/// fields, in that order, which fixes the deterministic attribute
/// ordering every other FCA guarantee builds on.
public struct FormalAttribute: Hashable, Codable, Sendable, Comparable {
    public let namespace: String
    public let key: String
    public let value: String

    public init(namespace: String, key: String, value: String) {
        self.namespace = namespace
        self.key = key
        self.value = value
    }

    public static func < (lhs: FormalAttribute, rhs: FormalAttribute) -> Bool {
        if lhs.namespace != rhs.namespace { return lhs.namespace < rhs.namespace }
        if lhs.key != rhs.key { return lhs.key < rhs.key }
        return lhs.value < rhs.value
    }
}
