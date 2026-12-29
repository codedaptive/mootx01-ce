// Intent-atom layer (distill_plus_converter.py): embedded user-fact atoms.

import Foundation

// MARK: - embeddedUserFactAtoms

/// Recovers user facts embedded after assistant scaffolding on one line.
///
/// Mirrors Python's ``_embedded_user_fact_atoms``.
func embeddedUserFactAtoms(_ scalars: [Unicode.Scalar]) -> [IntentAtom] {
    var factSpans: [(Int, Int)] = []
    var assistantSpans: [(Int, Int)] = []
    var otherSpans: [(Int, Int)] = []
    var prefixSpans: [(Int, Int)] = []
    var eligibleLines = 0
    var assistantScaffoldLines = 0
    var otherLines = 0
    var fenceChar: UInt32? = nil
    var sawFence = false

    for (lineStart, _, visible) in physicalLines(scalars) {
        let visSc = Array(visible.unicodeScalars)
        // Code-point count of the visible text, excluding its line terminator.
        let visibleLen = visSc.count
        // Offset just past the visible text, in the same coordinates as lineStart.
        let visibleEnd = lineStart + visibleLen

        let fenceMatches = fenceOpenREFinditer(visSc)
        if !fenceMatches.isEmpty {
            sawFence = true
            if let token = fenceMatches[0].groups[0] {
                let marker = token.unicodeScalars.first!.value
                if fenceChar == nil { fenceChar = marker }
                else if marker == fenceChar { fenceChar = nil }
            }
            continue
        }
        if fenceChar != nil || visible.unicodeScalars.allSatisfy(isPythonWhitespace) { continue }
        eligibleLines += 1

        let factMatches = embeddedUserFactREFinditer(visSc)
        if let fm = factMatches.first, let factText = fm.groups[0] {
            let factSc = Array(factText.unicodeScalars)
            // The scanner returns the fact text but not its offset. Use the first
            // occurrence of that text that starts inside the match, or the match
            // start when there is none.
            var factOffset = fm.start
            outer: for fi in fm.start ..< min(fm.end, visSc.count - factSc.count + 1) {
                guard fi + factSc.count <= visSc.count else { break }
                for k in 0 ..< factSc.count {
                    if visSc[fi + k] != factSc[k] { continue outer }
                }
                factOffset = fi
                break
            }
            let gStart = lineStart + factOffset
            let gEnd = gStart + factSc.count
            // Text before the fact, right-stripped. No prefix span when that is empty.
            var prefEnd = factOffset
            while prefEnd > 0 && isPythonWhitespace(visSc[prefEnd - 1]) { prefEnd -= 1 }
            if prefEnd > 0 { prefixSpans.append((lineStart, lineStart + prefEnd)) }
            factSpans.append((gStart, gEnd))
        } else if let (speaker, _) = knownSpeakerAtom(visible), knownAnswerSpeakers.contains(speaker) {
            assistantScaffoldLines += 1
            assistantSpans.append((lineStart, visibleEnd))
        } else {
            otherLines += 1
            otherSpans.append((lineStart, visibleEnd))
        }
    }

    // Reject non-embedded-transcript shapes
    if sawFence || factSpans.count < 4 || otherLines > 2
        || abs(assistantScaffoldLines - factSpans.count) > 1
        || factSpans.count * 2 < eligibleLines - 2 {
        return []
    }

    var inventory: [(Int, Int, String, String?, Bool)] = []
    for (s, e) in factSpans { inventory.append((s, e, "embedded-timestamped-user-fact", "user", true)) }
    for (s, e) in assistantSpans { inventory.append((s, e, "embedded-assistant-turn", "assistant", false)) }
    for (s, e) in otherSpans { inventory.append((s, e, "embedded-context-line", nil, false)) }
    for (s, e) in prefixSpans { inventory.append((s, e, "embedded-line-prefix", nil, false)) }
    inventory.sort { $0.0 < $1.0 }

    var atoms: [IntentAtom] = []
    for (s, e, kind, speaker, required) in inventory {
        appendExactAtom(&atoms, scalars: scalars, start: s, end: e,
                        kind: kind, speaker: speaker, hardRequired: required)
    }
    return atoms
}
