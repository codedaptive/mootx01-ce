// MeetingDecisionExtractor.swift
// This file is over 150 lines because `extract` reaches the private `parse`, `parseAssignment` and
// `finish` through the private `ParseResult`, which no other file can see.
//
// The controlled-decision grammar, locked in
// docs/reference/SUBSTRATEML_SPEC.md § 5.28.
// Line-anchored, one decision per line; anything the grammar cannot
// prove it understands resolves to Unknown WITH a reason — the extractor
// never guesses, because its output feeds the typed proving lane
// (ConflictProjection) where a wrong parse would manufacture evidence.
//
// Three accepted forms:
//   Decision: <entity>.<dimension> = <value>
//   Approved <dimension> for <entity>: <value>
//   Replaces decision <id>: <entity>.<dimension> = <value>
//
// Rejected to Unknown: pronoun entities, unregistered
// dimensions, values the rule's normalizer refuses (ambiguous dates,
// out-of-set tokens), quoted spans, hypothetical/reported-speech
// markers (if/would/might/reportedly/according to), multiple `=`.
//
// Pure: no clock, no I/O, no estate. The GLK wiring that files the
// extracted decisions as KGFacts lives in
// GeniusLocusKit/Brain/MeetingDecisionCapture.swift.

import Foundation

/// The controlled-decision grammar (SUBSTRATEML_SPEC §5.28). Deterministic; the registry
/// decides which dimensions exist and what values parse.
public enum MeetingDecisionExtractor {

    /// Extract every decision from `transcript` under `registry`.
    public static func extract(
        transcript: String,
        registry: ConflictRuleRegistry
    ) -> MeetingDecisionExtraction {
        var decisions: [ExtractedDecision] = []
        var rejected: [RejectedDecisionLine] = []

        for (index, rawLine) in transcript
            .split(separator: "\n", omittingEmptySubsequences: false)
            .enumerated()
        {
            let lineNumber = index + 1
            let line = rawLine.trimmingCharacters(in: .whitespaces)
            guard looksLikeDecisionLine(line) else { continue }

            switch parse(line: line, registry: registry) {
            case .success(var decision):
                decision = ExtractedDecision(
                    entity: decision.entity, dimension: decision.dimension,
                    ruleID: decision.ruleID, rawValue: decision.rawValue,
                    normalizedValue: decision.normalizedValue,
                    replacesID: decision.replacesID, line: lineNumber)
                decisions.append(decision)
            case .failure(let reason):
                rejected.append(RejectedDecisionLine(
                    line: lineNumber, reason: reason))
            }
        }
        return MeetingDecisionExtraction(decisions: decisions, rejected: rejected)
    }

    /// A line participates in the grammar only when it opens with one of
    /// the three accepted form prefixes (case-sensitive by design — the
    /// controlled register is part of the contract).
    static func looksLikeDecisionLine(_ line: String) -> Bool {
        line.hasPrefix("Decision:") || line.hasPrefix("Approved ")
            || line.hasPrefix("Replaces decision ")
    }

    private enum ParseResult {
        case success(ExtractedDecision)
        case failure(DecisionRejectReason)
    }

    private static func parse(
        line: String, registry: ConflictRuleRegistry
    ) -> ParseResult {
        // Whole-line rejections first (SUBSTRATEML_SPEC §5.28): quoted spans, markers,
        // multiple `=` — these veto regardless of form.
        if line.contains("\"") || line.contains("“") || line.contains("”")
            || line.contains("'") {
            return .failure(.quotedSpan)
        }
        let lowered = line.lowercased()
        let words = lowered
            .split(whereSeparator: { !$0.isLetter })
            .map(String.init)
        if hypotheticalMarkers.contains(where: words.contains)
            || lowered.contains(reportedSpeechPhrase) {
            return .failure(.hypotheticalMarker)
        }
        if line.filter({ $0 == "=" }).count > 1 {
            return .failure(.multipleEquals)
        }

        // Form 3 first (its prefix contains no `:` before the id).
        if line.hasPrefix("Replaces decision ") {
            let rest = String(line.dropFirst("Replaces decision ".count))
            guard let colon = rest.firstIndex(of: ":") else {
                return .failure(.noGrammarMatch)
            }
            let replacedID = String(rest[..<colon])
                .trimmingCharacters(in: .whitespaces)
            guard !replacedID.isEmpty else { return .failure(.noGrammarMatch) }
            let assignment = String(rest[rest.index(after: colon)...])
            return parseAssignment(
                assignment, replacesID: replacedID, registry: registry)
        }

        // Form 1: `Decision: <entity>.<dimension> = <value>`.
        if line.hasPrefix("Decision:") {
            let assignment = String(line.dropFirst("Decision:".count))
            return parseAssignment(
                assignment, replacesID: nil, registry: registry)
        }

        // Form 2: `Approved <dimension> for <entity>: <value>`.
        if line.hasPrefix("Approved ") {
            let rest = String(line.dropFirst("Approved ".count))
            guard let forRange = rest.range(of: " for ") else {
                return .failure(.noGrammarMatch)
            }
            let dimensionRaw = String(rest[..<forRange.lowerBound])
            let tail = String(rest[forRange.upperBound...])
            guard let colon = tail.firstIndex(of: ":") else {
                return .failure(.noGrammarMatch)
            }
            let entity = String(tail[..<colon]).trimmingCharacters(in: .whitespaces)
            let value = String(tail[tail.index(after: colon)...])
                .trimmingCharacters(in: .whitespaces)
            return finish(
                entity: entity, dimensionRaw: dimensionRaw, value: value,
                replacesID: nil, registry: registry)
        }
        return .failure(.noGrammarMatch)
    }

    /// Parse ` <entity>.<dimension> = <value>` (forms 1 and 3).
    private static func parseAssignment(
        _ assignment: String, replacesID: String?,
        registry: ConflictRuleRegistry
    ) -> ParseResult {
        guard let equals = assignment.firstIndex(of: "=") else {
            return .failure(.noGrammarMatch)
        }
        let lhs = String(assignment[..<equals]).trimmingCharacters(in: .whitespaces)
        let value = String(assignment[assignment.index(after: equals)...])
            .trimmingCharacters(in: .whitespaces)
        // Entity may itself contain dots (scoped ids); the DIMENSION is
        // the last dot component.
        guard let lastDot = lhs.lastIndex(of: "."), lastDot != lhs.startIndex else {
            return .failure(.noGrammarMatch)
        }
        let entity = String(lhs[..<lastDot]).trimmingCharacters(in: .whitespaces)
        let dimensionRaw = String(lhs[lhs.index(after: lastDot)...])
        return finish(
            entity: entity, dimensionRaw: dimensionRaw, value: value,
            replacesID: replacesID, registry: registry)
    }

    /// Shared validation tail: entity → dimension → value, in the
    /// precedence tests pin (pronoun before unregistered before value).
    private static func finish(
        entity: String, dimensionRaw: String, value: String,
        replacesID: String?, registry: ConflictRuleRegistry
    ) -> ParseResult {
        guard !entity.isEmpty, !value.isEmpty else {
            return .failure(.noGrammarMatch)
        }
        if pronouns.contains(ConflictNormalize.enumToken(entity)) {
            return .failure(.pronounEntity)
        }
        // Exact dimension lookup first; then the `decision:` namespace —
        // the grammar's forms say "Decision"/"Approved", so a bare
        // `launch_date` reaches `decision:launch_date` without the
        // author spelling the namespace. Both lookups are exact-match;
        // nothing fuzzy.
        let dimension = ConflictNormalize.dimensionKey(dimensionRaw)
        guard let rule = registry.rule(forDimension: dimension)
            ?? registry.rule(forDimension: "decision:\(dimension)") else {
            return .failure(.unregisteredDimension)
        }
        guard let normalized = rule.normalize(value) else {
            return .failure(.parseAmbiguous)
        }
        return .success(ExtractedDecision(
            entity: entity, dimension: rule.dimension, ruleID: rule.ruleID,
            rawValue: value, normalizedValue: normalized,
            replacesID: replacesID, line: 0))
    }
}
