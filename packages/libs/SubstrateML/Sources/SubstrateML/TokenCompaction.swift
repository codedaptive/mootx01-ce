// TokenCompaction.swift
//
// The token-compaction transform and the token-count
// estimator (SUBSTRATEML_SPEC § 5.30). ONE pure transform, two uses:
//
//   • the short-item distillation path (§7.5) — items under 3 sentences
//     get their distilled rendering by compacting the content directly;
//   • the tokenized-on-read hydration variants (§10.1) —
//     `content_tokenized` / `distilled_tokenized` are computed at
//     retrieval time by this same transform and never stored.
//
// The matrix-path Stage 5 rendering (§7.4) also compacts each unit
// sentence through this transform.
//
// DETERMINISM CONTRACT (§5.3 rule 6): given the same input string the
// output is byte-identical across runs and across ports. Everything here
// is fixed-table, integer, and ASCII-case arithmetic — no locale, no ICU,
// no Foundation string APIs whose behavior could differ across platforms.
// Conformance vectors: TokenCompactionConformanceTests.
//
// FORMAT RULES implemented (SPEC §5.3, priority order):
//   1. Propositional fidelity — negation and quantifiers ALWAYS survive
//      (they are never in the drop tables); entities, numbers, units,
//      dates pass through verbatim unless their folded core is a table
//      word. Matching folds ASCII capitals to lowercase first, so "The"
//      drops like "the"; a token containing a digit or a non-ASCII letter
//      is never folded to a table entry and survives.
//   2. Stopword/filler removal — a fixed, deliberately CONSERVATIVE list:
//      only words whose removal cannot flip or ambiguate a proposition
//      (articles, intensifier fillers, pleasantries, bare present
//      copulas). Ambiguous words ("well", "just", "mean") are excluded
//      because they have noun/adjective readings rule 1 protects.
//   3. Dense wording — a fixed phrase-rewrite table (longest match wins).
//      Perfect-passive auxiliaries compress ("has been moved" → "moved");
//      tense-CHANGING rewrites (e.g. "will be" → "") are deliberately
//      absent because rule 1 outranks rule 3.
//   4. Minimal markup — decorative Unicode punctuation normalizes to
//      ASCII; no markdown is produced.
//   5. Single spacing — whitespace runs collapse; a dropped token's
//      trailing clause punctuation migrates to the previous token so
//      clause structure survives.

import Foundation

/// The §7.6 token-compaction transform and §6 token estimator. No
/// instances — a namespace of pure functions.
public enum TokenCompaction {

    /// ASCII clause punctuation that migrates when its carrier token drops.
    private static let clausePunctuation: Set<Character> = [".", ",", ";", ":", "!", "?"]

    // MARK: - compact

    /// Apply the §7.6 transform. Pure and deterministic.
    public static func compact(_ text: String) -> String {
        // Rule 4: normalize decorative Unicode punctuation to ASCII first
        // so the tokenizer and tables see one spelling.
        let normalized = normalizeUnicodePunctuation(text)

        // Rule 5: tokenize on any whitespace run (spaces, tabs, newlines,
        // blank-line runs all collapse).
        let tokens = normalized.split(whereSeparator: { $0.isWhitespace }).map(String.init)
        guard !tokens.isEmpty else { return "" }

        // Word cores (lowercased, ASCII case fold only) for table matching.
        let cores = tokens.map { lowercaseCore(of: $0) }

        var out: [String] = []
        var i = 0
        while i < tokens.count {
            // Rule 3: longest phrase match at this position.
            if let (matchLen, replacement) = phraseMatch(cores: cores, at: i) {
                // Trailing clause punctuation of the LAST matched token
                // survives the rewrite (the clause boundary is real content).
                let trailing = trailingPunctuation(of: tokens[i + matchLen - 1])
                if replacement.isEmpty {
                    migrate(punctuation: trailing, onto: &out)
                } else {
                    var words = replacement
                    words[words.count - 1] += trailing
                    out.append(contentsOf: words)
                }
                i += matchLen
                continue
            }
            // Rule 2: single-word drop, guarded by rule 1. The core is
            // ASCII-case-folded (lowercaseCore), so "The" matches "the" and
            // is dropped. A core with a digit or a non-ASCII letter cannot
            // equal an ASCII table entry, so numbers, dates and non-ASCII
            // words survive.
            if stopwords.contains(cores[i]) {
                migrate(punctuation: trailingPunctuation(of: tokens[i]), onto: &out)
                i += 1
                continue
            }
            out.append(tokens[i])
            i += 1
        }

        // Rule 5: single spaces; then repair sentence-initial casing that
        // article drops exposed ("the plan works." → "plan works." →
        // "Plan works."). ASCII-only uppercase.
        return recapitalizeSentences(out.joined(separator: " "))
    }

    /// The token's trailing run of clause punctuation (".,;:!?").
    private static func trailingPunctuation(of token: String) -> String {
        var suffix = ""
        for ch in token.reversed() {
            if clausePunctuation.contains(ch) {
                suffix.insert(ch, at: suffix.startIndex)
            } else {
                break
            }
        }
        return suffix
    }

    /// Migrate a dropped token's trailing clause punctuation onto the
    /// previous emitted token — unless it already ends with clause
    /// punctuation (no doubling, rule 5) or there is no previous token.
    private static func migrate(punctuation: String, onto out: inout [String]) {
        guard !punctuation.isEmpty, let last = out.last, let lastChar = last.last,
              !clausePunctuation.contains(lastChar) else { return }
        out[out.count - 1] += punctuation
    }

    /// Longest phrase-table match at token position `i`, or nil.
    private static func phraseMatch(
        cores: [String], at i: Int
    ) -> (length: Int, replacement: [String])? {
        var best: (length: Int, replacement: [String])? = nil
        for (match, replacement) in phrases {
            let len = match.count
            guard i + len <= cores.count else { continue }
            guard best == nil || len > best!.length else { continue }
            var matched = true
            for k in 0..<len where cores[i + k] != match[k] {
                matched = false
                break
            }
            if matched {
                best = (len, replacement)
            }
        }
        return best
    }
}
