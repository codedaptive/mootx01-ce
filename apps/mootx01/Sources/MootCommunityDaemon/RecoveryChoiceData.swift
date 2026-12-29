// RecoveryChoiceData.swift
// Plain carrier of one RecoveryChoice across actor boundaries, without JSONValue (CORE-03).

/// Data for one recovery choice — maps to `RecoveryChoice` in the contract.
public struct RecoveryChoiceData: Sendable {
    public let id: String
    public let title: String
    public let consequence: String
    public let isDestructive: Bool

    public init(id: String, title: String, consequence: String, isDestructive: Bool) {
        self.id = id; self.title = title; self.consequence = consequence
        self.isDestructive = isDestructive
    }
}
