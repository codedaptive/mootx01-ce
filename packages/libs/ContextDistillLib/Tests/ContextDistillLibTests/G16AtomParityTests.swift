// G-16 oracle parity: speaker, turn and intent-atom sections. Helpers: TestSupport+G16.swift.

import Foundation
import Testing
@testable import ContextDistillLib

@Test("G-16 known_speaker")
func g16KnownSpeaker() throws {
    let section = "known_speaker"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        // A non-speaker line is compared as JSON null, matching the vector.
        let actual: Any
        if let hit = knownSpeakerAtom(input) {
            actual = ["speaker": hit.speaker, "body_start": hit.bodyOffset] as [String: Any]
        } else {
            actual = NSNull()
        }
        g16Check(section, name, actual: actual, expected: expected)
    }
}

@Test("G-16 speaker_turns")
func g16SpeakerTurns() throws {
    let section = "speaker_turns"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        let actual: [[String: Any]] = speakerTurns(Array(input.unicodeScalars)).map { turn -> [String: Any] in
            [
                "start": turn.start,
                "end": turn.end,
                "first_line_end": turn.firstLineEnd,
                "body_start": turn.bodyStart,
                "speaker": turn.speaker,
            ]
        }
        g16Check(section, name, actual: actual, expected: expected)
    }
}

@Test("G-16 intent_atoms")
func g16IntentAtoms() throws {
    let section = "intent_atoms"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        // Use the public entry so LF handling must preserve answer-subatom kinds.
        let actual: [[String: Any]] = intentAtoms(input).atoms.map { atom in
            [
                "atom_id": atom.atomID,
                "start": atom.start,
                "end": atom.end,
                "text": atom.text,
                "kind": atom.kind,
                "speaker": atom.speaker.map { $0 as Any } ?? NSNull(),
                "dependencies": atom.dependencies,
                "hard_required": atom.hardRequired,
            ]
        }
        g16Check(section, name, actual: actual, expected: expected)
    }
}

@Test("G-16 normalized_atom_text")
func g16NormalizedAtomText() throws {
    let section = "normalized_atom_text"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? [String: String],
              let kind = input["kind"], let text = input["text"],
              let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        // Only kind and text feed the normalisation; the span fields are placeholders.
        let atom = IntentAtom(atomID: 0, start: 0, end: text.unicodeScalars.count, text: text, kind: kind)
        g16Check(section, name, actual: normalizedAtomText(atom), expected: expected)
    }
}

@Test("G-16 render_peer_attributed_prose")
func g16RenderPeerAttributedProse() throws {
    let section = "render_peer_attributed_prose"
    for c in try g16Cases(section) {
        let name = g16Name(c)
        guard let input = c["input"] as? String, let expected = c["expected"] else {
            g16Malformed(section, name)
            continue
        }
        g16Check(section, name, actual: renderPeerAttributedProse(input), expected: expected)
    }
}
