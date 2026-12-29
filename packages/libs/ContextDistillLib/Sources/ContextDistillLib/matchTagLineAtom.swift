// Intent-atom layer (distill_plus_converter.py): a known speaker-tag line.

import Foundation

/// Matches a TAG_LINE only when its label is a pinned dialogue role.
func matchTagLineAtom(_ line: String) -> (speaker: String, bodyOffset: Int)? {
    guard let match = matchAnyTagLineAtom(line),
          knownSpeakersAtom.contains(match.speaker) || match.speaker.hasPrefix("speaker ") else {
        return nil
    }
    return match
}
