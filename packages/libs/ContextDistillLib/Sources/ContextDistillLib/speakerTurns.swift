// Intent-atom layer (distill_plus_converter.py): speaker turns; mirrors _speaker_turns.

import Foundation

// MARK: - speakerTurns

/// Parses speaker turns from `scalars`, skipping labels inside fenced blocks.
///
/// Mirrors Python's ``_speaker_turns``.
public func speakerTurns(_ scalars: [Unicode.Scalar]) -> [SpeakerTurn] {
    var markers: [(lineStart: Int, lineEnd: Int, bodyStart: Int, speaker: String)] = []
    var fenceChar: UInt32? = nil

    for (lineStart, lineEnd, visible) in physicalLines(scalars) {
        let visScalars = Array(visible.unicodeScalars)
        // FENCE_OPEN_RE: ^\s*(`{3,}|~{3,})
        let fenceMatches = fenceOpenREFinditer(visScalars)
        if !fenceMatches.isEmpty, let token = fenceMatches[0].groups[0] {
            let marker = token.unicodeScalars.first!.value
            if fenceChar == nil {
                fenceChar = marker
            } else if marker == fenceChar {
                fenceChar = nil
            }
            continue
        }
        if fenceChar != nil { continue }

        if let (speaker, bodyLocalOffset) = matchTagLineAtom(visible) {
            let bodyStart = lineStart + bodyLocalOffset
            markers.append((lineStart, lineEnd, bodyStart, speaker))
        }
    }

    var turns: [SpeakerTurn] = []
    for (idx, m) in markers.enumerated() {
        let turnEnd = idx + 1 < markers.count ? markers[idx + 1].lineStart : scalars.count
        turns.append(SpeakerTurn(
            start: m.lineStart,
            end: turnEnd,
            firstLineEnd: m.lineEnd,
            bodyStart: m.bodyStart,
            speaker: m.speaker
        ))
    }
    return turns
}

// MARK: - Convenience overloads (String input)

/// Convenience: build speaker turns from a `String`.
public func speakerTurns(_ source: String) -> [SpeakerTurn] {
    speakerTurns(Array(source.unicodeScalars))
}
