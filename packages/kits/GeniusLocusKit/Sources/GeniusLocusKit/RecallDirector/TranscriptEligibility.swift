// TranscriptEligibility.swift — GeniusLocusKit
//
// Part of the retrieval-time cross-encoder stage; CrossEncoderStage.swift's
// header describes the stage.

import Foundation
import CorpusKit
import LocusKit

/// Source-based transcript admission. A declared transcript kind is
/// authoritative; older seeds qualify only when the complete stored body is
/// a sequence of role turns. Quoted dialogue inside ordinary prose therefore
/// cannot qualify by itself.
public enum TranscriptEligibility {
    public static let policyVersion = StrictTranscriptRerankOutcome.policyVersion

    public enum Reason: String, Sendable, Equatable {
        case declaredTranscript
        case legacyRoleTurns
        case notTranscript
    }

    public static func classify(_ drawer: Drawer) -> Reason {
        if drawer.contentKind == .transcript { return .declaredTranscript }
        let roles: Set<String> = ["user", "assistant", "system", "human", "ai", "speaker", "agent", "customer"]
        func header(_ line: Substring) -> String? {
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            guard let separator = trimmed.firstIndex(of: ":") else { return nil }
            let role = trimmed[..<separator].trimmingCharacters(in: .whitespaces).lowercased()
            return roles.contains(role) ? String(trimmed[trimmed.index(after: separator)...]) : nil
        }
        let lines = drawer.content.split(omittingEmptySubsequences: false, whereSeparator: \.isNewline)
        guard let first = lines.first(where: { !$0.trimmingCharacters(in: .whitespaces).isEmpty }),
              header(first) != nil else { return .notTranscript }
        var turns = 0
        var currentTurnHasBody = false
        for line in lines {
            if let headerBody = header(line) {
                if turns > 0, !currentTurnHasBody { return .notTranscript }
                turns += 1
                currentTurnHasBody = !headerBody.trimmingCharacters(in: .whitespaces).isEmpty
            } else if turns > 0, !line.trimmingCharacters(in: .whitespaces).isEmpty {
                currentTurnHasBody = true
            }
        }
        return turns >= 2 && currentTurnHasBody ? .legacyRoleTurns : .notTranscript
    }
}
