// Intent-atom layer (distill_plus_converter.py): named-peer speaker turns.

import Foundation

// Metadata labels that must never be treated as named conversation peers.
// Mirrors PEER_FIELD_LABELS in the v23 Python authority.
private let peerFieldLabels: Set<String> = [
    "address", "country", "date", "email", "entity", "id", "location",
    "name", "notes", "phone", "place", "quantity", "status", "subject",
    "title", "type",
]

/// Parses a strict alternating two-person transcript whose speakers use
/// ordinary names rather than pinned chat roles.
///
/// The topology thresholds mirror `_peer_speaker_turns` in the v23 Python
/// authority: exactly two labels, at least six tagged turns, at least 90%
/// tagged-line coverage, and at least 75% switching. Labels used as ordinary
/// metadata fields are excluded. Lines inside fenced blocks are ignored.
func peerSpeakerTurns(_ scalars: [Unicode.Scalar]) -> [SpeakerTurn] {
    var visibleLineCount = 0
    var markers: [(lineStart: Int, lineEnd: Int, bodyStart: Int, speaker: String)] = []
    var labels: [String] = []
    var fenceChar: UInt32? = nil

    for (lineStart, lineEnd, visible) in physicalLines(scalars) {
        let visibleScalars = Array(visible.unicodeScalars)
        let fenceMatches = fenceOpenREFinditer(visibleScalars)
        if !fenceMatches.isEmpty, let token = fenceMatches[0].groups[0],
           let marker = token.unicodeScalars.first?.value {
            if fenceChar == nil {
                fenceChar = marker
            } else if marker == fenceChar {
                fenceChar = nil
            }
            continue
        }
        if fenceChar != nil || pyStrip(visibleScalars).isEmpty { continue }

        visibleLineCount += 1
        guard let match = matchAnyTagLineAtom(visible) else { continue }
        labels.append(match.speaker)
        markers.append((lineStart, lineEnd, lineStart + match.bodyOffset, match.speaker))
    }

    let distinct = Set(labels)
    let switches = zip(labels, labels.dropFirst()).filter { pair in
        pair.0 != pair.1
    }.count
    guard labels.count >= 6,
          distinct.count == 2,
          distinct.isDisjoint(with: knownSpeakersAtom),
          distinct.isDisjoint(with: peerFieldLabels),
          labels.count * 100 / max(1, visibleLineCount) >= 90,
          switches * 100 / max(1, labels.count - 1) >= 75 else {
        return []
    }

    return markers.enumerated().map { index, marker in
        SpeakerTurn(
            start: marker.lineStart,
            end: index + 1 < markers.count ? markers[index + 1].lineStart : scalars.count,
            firstLineEnd: marker.lineEnd,
            bodyStart: marker.bodyStart,
            speaker: marker.speaker
        )
    }
}
