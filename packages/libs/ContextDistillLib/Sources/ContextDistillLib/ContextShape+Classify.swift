// ContextShape.classify: the port of classify_record.
// Over the line limit: classify is one function computing every feature and score in order; it is kept whole.

import Foundation

// MARK: - KNOWN_SPEAKERS
// Mirrors: KNOWN_SPEAKERS in record_shape_classifier.py
private let knownSpeakers: Set<String> = [
    "user", "assistant", "human", "system", "customer", "agent",
    "interviewer", "interviewee", "speaker", "participant",
]

// MARK: - _pct
// Python: def _pct(numerator, denominator): return 0 if denominator <= 0 else numerator * 100 // denominator
//
// Python // is floor division.  For non-negative integer operands, Swift's /
// (truncating toward zero) produces the same result.

/// Integer percentage: `numerator * 100 / denominator`.
/// Returns 0 when denominator ≤ 0.  Mirrors `_pct` in record_shape_classifier.py.
@inline(__always)
private func pct(_ numerator: Int, _ denominator: Int) -> Int {
    denominator <= 0 ? 0 : numerator * 100 / denominator
}

extension ContextShape {

    // MARK: classify

    /// Classifies the structural topology of `content` without using corpus or
    /// outcome knowledge.
    ///
    /// A faithful port of `classify_record(content: str) -> ShapeDecision` from
    /// record_shape_classifier.py.  Every computation uses integer arithmetic
    /// to match the Python reference byte-for-byte.  No regex engine is used;
    /// all pattern matching is done via hand-written Unicode-scalar scanners.
    ///
    /// - Parameter content: The raw source text of an estate record.
    ///   Corresponds to Python's `content: str` argument.
    /// - Returns: A ``ShapeDecision`` whose ``features``, ``scores``, ``labels``,
    ///   ``primary``, and ``confidenceMargin`` fields match the oracle JSONL vectors
    ///   exactly when serialised to canonical JSON.
    public static func classify(_ content: String) -> ShapeDecision {

        // Python splitlines boundaries include U+001C–U+001E but not U+001F;
        // CRLF is one break, and line terminators are excluded.
        let splitLines = pySplitlines(Array(content.unicodeScalars)).map {
            String(String.UnicodeScalarView($0))
        }
        let lines = splitLines.filter {
            !pyStrip(Array($0.unicodeScalars)).isEmpty
        }
        let lineCount = max(1, lines.count)

        var tags: [String] = []
        var knownSpeakerLines = 0
        for line in lines {
            guard let (tag, _) = matchTagLine(line) else { continue }
            tags.append(tag)
            if knownSpeakers.contains(tag) || tag.hasPrefix("speaker ") {
                knownSpeakerLines += 1
            }
        }

        // Counter.most_common(2) returns the two highest-count entries.
        // For ties, Python's heapq.nlargest may return either; however, summing
        // the top-2 counts is the same regardless of which tied element is chosen.
        var tagCountMap: [String: Int] = [:]
        for tag in tags { tagCountMap[tag, default: 0] += 1 }
        let sortedCounts = tagCountMap.values.sorted(by: >)
        let top2TagLines = sortedCounts.prefix(2).reduce(0, +)

        let tagSwitches = zip(tags, tags.dropFirst()).filter { $0.0 != $0.1 }.count

        // Line-based structural counts
        let dateLeadLines = lines.filter { matchDateLead($0) }.count
        let bulletLines   = lines.filter { matchBulletLead($0) }.count
        let headingLines  = lines.filter { matchHeadingLead($0) }.count

        // Pipe-split applied to raw content (not individual lines).
        // Non-empty parts only (after strip), matching Python's list comprehension.
        let pipeSegments = splitByPipe(content).filter {
            !pyStrip(Array($0.unicodeScalars)).isEmpty
        }
        let pipePartsCount     = pipeSegments.count
        let pipeDatePartsCount = pipeSegments.filter { matchDateLead($0) }.count

        // Content-wide pattern counts (applied to the full raw content string)
        let dateMentions   = countDateAny(content)
        let numberMentions = countNumberAny(content)
        let emailMentions  = countEmail(content)

        // len(content) in Python counts Unicode code points (scalar values).
        // Swift String.unicodeScalars.count gives the same number.
        let contentLen = content.unicodeScalars.count

        // Python // is floor division; for non-negative Int operands, Swift / is identical.
        let averageLineChars = contentLen / lineCount

        // ── features ─────────────────────────────────────────────────────────
        // Keys and computation order match Python's features dict.
        let features: [String: Int] = [
            "chars": contentLen,
            "lines": lines.count,
            "tag_lines": tags.count,
            "distinct_tags": tagCountMap.count,
            "known_speaker_lines": knownSpeakerLines,
            "tag_line_pct":     pct(tags.count,      lineCount),
            "top2_tag_pct":     pct(top2TagLines,    tags.count),
            "tag_switch_pct":   pct(tagSwitches,     max(1, tags.count - 1)),
            "date_lead_lines": dateLeadLines,
            "date_lead_pct":    pct(dateLeadLines,   lineCount),
            "bullet_lines": bulletLines,
            "bullet_line_pct":  pct(bulletLines,     lineCount),
            "heading_lines": headingLines,
            "pipe_parts": pipePartsCount,
            "pipe_date_parts": pipeDatePartsCount,
            "date_mentions": dateMentions,
            "number_mentions": numberMentions,
            "email_mentions": emailMentions,
            "average_line_chars": averageLineChars,
        ]

        // ── scores ────────────────────────────────────────────────────────────
        var scores: [String: Int] = [
            "dialogue": 0, "timeline": 0, "outline": 0,
            "entity_dense": 0, "prose": 0,
        ]

        // Dialogue: requires repeated speaker structure, not merely colon-headed lines.
        // Known user/assistant labels are strong evidence; arbitrary character names
        // can still qualify through repetition and alternation.
        if tags.count >= 4                            { scores["dialogue"]!    += 5 }
        if features["tag_line_pct"]!   >= 25          { scores["dialogue"]!    += 2 }
        if features["top2_tag_pct"]!   >= 60          { scores["dialogue"]!    += 4 }
        if features["tag_switch_pct"]! >= 50          { scores["dialogue"]!    += 2 }
        if knownSpeakerLines >= 2                     { scores["dialogue"]!    += 4 }

        // Timeline: dated-line dominance or pipe-separated date columns.
        if dateLeadLines >= 3                         { scores["timeline"]!    += 7 }
        if features["date_lead_pct"]!  >= 25          { scores["timeline"]!    += 4 }
        if pipeDatePartsCount >= 3                    { scores["timeline"]!    += 5 }
        if dateMentions >= 5                          { scores["timeline"]!    += 2 }

        // Outline: bullet/heading density or pipe-column structure.
        if bulletLines >= 3                           { scores["outline"]!     += 7 }
        if features["bullet_line_pct"]! >= 20         { scores["outline"]!     += 4 }
        if headingLines >= 2                          { scores["outline"]!     += 4 }
        if pipePartsCount >= 5                        { scores["outline"]!     += 3 }

        // Entity-dense: high ratio of dates, numbers, and emails to content length.
        let scalarMentions = dateMentions + numberMentions + emailMentions
        if scalarMentions >= 8                        { scores["entity_dense"]! += 5 }
        if scalarMentions * 1000 / max(1, contentLen) >= 3 { scores["entity_dense"]! += 3 }
        if emailMentions > 0                          { scores["entity_dense"]! += 2 }

        // Prose: short, long-line, or completely unstructured text.
        if lines.count <= 4                           { scores["prose"]!       += 4 }
        if averageLineChars >= 120                    { scores["prose"]!       += 3 }
        if tags.isEmpty && dateLeadLines == 0 && bulletLines == 0 { scores["prose"]! += 4 }

        // ── active labels ─────────────────────────────────────────────────────
        // Note: scores is an unordered dict in both Python and Swift; `active`
        // is only used after being sorted into `ranked`, so initial order is irrelevant.
        var active = scores.filter { $0.value >= 6 }.map { $0.key }

        // Computed BEFORE the fallback so it reflects the un-modified active set.
        let structuralOrder = ["dialogue", "timeline", "outline"]
        let structural = structuralOrder.filter { active.contains($0) }

        if active.isEmpty { active = ["prose"] }

        // Stable sort: ties in score → alphabetical by label name.
        let ranked = active.sorted { a, b in
            let sa = scores[a, default: 0]
            let sb = scores[b, default: 0]
            if sa != sb { return sa > sb }
            return a < b  // alphabetical tiebreaker, matching Python's tuple comparison
        }

        let primary: String
        let labels: [String]
        if structural.count >= 2 {
            primary = "hybrid"
            labels = ["hybrid"] + ranked
        } else {
            primary = ranked[0]
            labels = ranked
        }

        // confidence_margin: top score − second score across all five categories.
        let orderedScores = scores.values.sorted(by: >)
        // scores always has exactly 5 entries; orderedScores always has indices 0 and 1.
        let confidenceMargin = orderedScores[0] - orderedScores[1]

        return ShapeDecision(
            primary: primary,
            labels: labels,
            scores: scores,
            features: features,
            confidenceMargin: confidenceMargin
        )
    }
}
