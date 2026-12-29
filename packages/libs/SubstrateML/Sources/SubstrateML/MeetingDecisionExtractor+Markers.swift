// MeetingDecisionExtractor+Markers.swift
//
// The pronoun and hypothetical-marker tables of `MeetingDecisionExtractor`
// (MeetingDecisionExtractor.swift).

import Foundation

extension MeetingDecisionExtractor {
    /// Pronoun list for the entity slot (case-insensitive, F11).
    static let pronouns: Set<String> = [
        "i", "you", "he", "she", "it", "we", "they",
        "him", "her", "them", "us", "me",
        "his", "hers", "its", "their", "theirs", "our", "ours",
        "this", "that", "these", "those", "someone", "everyone", "anybody",
    ]

    /// Hypothetical / reported-speech markers (whole-word, lowercased).
    static let hypotheticalMarkers = ["if", "would", "might", "reportedly"]
    /// Multi-word marker checked as a substring of the lowercased line.
    static let reportedSpeechPhrase = "according to"
}
