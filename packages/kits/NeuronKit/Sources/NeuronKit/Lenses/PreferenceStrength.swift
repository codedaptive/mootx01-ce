// PreferenceStrength.swift
//
// One room's learned preference strength, returned by `NeuronKit.learnedPreference` (NeuronKit+LearnedPreference.swift).

import Foundation

/// One room's learned preference strength on the Bradley-Terry log scale,
/// re-centred so the neutral baseline reads 0. Positive = preferred relative to
/// neutral; the curation counts that produced it are carried through.
public struct PreferenceStrength: Sendable, Equatable, Codable {
    public let label: String
    public let strength: Double
    public let confidenceLow: Double
    public let confidenceHigh: Double
    public let endorsements: Int
    public let dismissals: Int
    public init(label: String, strength: Double, confidenceLow: Double,
                confidenceHigh: Double, endorsements: Int, dismissals: Int) {
        self.label = label
        self.strength = strength
        self.confidenceLow = confidenceLow
        self.confidenceHigh = confidenceHigh
        self.endorsements = endorsements
        self.dismissals = dismissals
    }
}
