// Intent-atom layer (distill_plus_converter.py): turn bodies and the substantive-turn test.

import Foundation

// MARK: - turnBody / substantiveTurn / shortOperative

/// Returns the body text of a turn (stripped).
func turnBody(scalars: [Unicode.Scalar], turn: SpeakerTurn) -> String {
    scalarsToString(pyStrip(Array(scalars[turn.bodyStart ..< turn.end])))
}

/// Returns `true` when a turn has substantive content.
///
/// Mirrors Python's ``_substantive_turn``.
func substantiveTurn(scalars: [Unicode.Scalar], turn: SpeakerTurn) -> Bool {
    let body = turnBody(scalars: scalars, turn: turn)
    guard !body.isEmpty else { return false }
    let bodySc = Array(body.unicodeScalars)
    let len = bodySc.count
    // Each check is a fullmatch: the scanner's first match must cover the whole body.
    let filler = turnFillerREFinditer(bodySc)
    if !filler.isEmpty && filler[0].start == 0 && filler[0].end == len { return false }
    let boilerplate = assistantBoilerplateREFinditer(bodySc)
    if !boilerplate.isEmpty && boilerplate[0].start == 0 && boilerplate[0].end == len { return false }
    return true
}
