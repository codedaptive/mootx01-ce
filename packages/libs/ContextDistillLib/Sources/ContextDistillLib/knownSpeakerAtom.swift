// Intent-atom layer (distill_plus_converter.py): the known speaker of a line.

import Foundation

// MARK: - knownSpeakerAtom

/// Returns the casefolded speaker name and code-point body-start offset within
/// `line`, or `nil` when `line` is not a known-speaker label.
///
/// Mirrors Python's ``_known_speaker``.
func knownSpeakerAtom(_ line: String) -> (speaker: String, bodyOffset: Int)? {
    matchTagLineAtom(line)
}
