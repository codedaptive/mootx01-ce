// Intent-atom layer (distill_plus_converter.py): the document-question exchange.

import Foundation

/// Returns `true` when `text` is a short operative request (≤ 280 UTF-8 bytes).
///
/// Mirrors Python's ``_short_operative``.
private func shortOperative(_ text: String) -> Bool {
    let body = scalarsToString(pyStrip(Array(text.unicodeScalars)))
    guard !body.isEmpty, body.utf8.count <= 280 else { return false }
    if body.contains("?") { return true }
    return !operativeREFinditer(Array(body.unicodeScalars)).isEmpty
}

// MARK: - findDocumentExchange

/// Detects a user-supplies-document → assistant-transforms pattern.
///
/// Mirrors Python's ``_find_document_exchange``.
func findDocumentExchange(
    scalars: [Unicode.Scalar],
    turns: [SpeakerTurn]
) -> (requestTurn: SpeakerTurn, documentStart: Int, answerTurn: SpeakerTurn)? {
    for (index, turn) in turns.enumerated() {
        guard knownUserSpeakers.contains(turn.speaker) else { continue }
        let firstBody = scalarsToString(pyStrip(Array(scalars[turn.bodyStart ..< turn.firstLineEnd])))
        guard shortOperative(firstBody) else { continue }
        let continuationStart = turn.firstLineEnd
        let answers = turns[(index + 1)...].filter {
            knownAnswerSpeakers.contains($0.speaker) && substantiveTurn(scalars: scalars, turn: $0)
        }
        guard let answer = answers.last else { continue }
        let continuation = scalarsToString(Array(scalars[continuationStart ..< answer.start]))
        guard continuation.utf8.count >= 800 else { continue }
        let immediatePayload = scalarsToString(Array(scalars[continuationStart ..< turn.end]))
        guard immediatePayload.utf8.count >= 800 else { continue }
        return (turn, continuationStart, answer)
    }
    return nil
}
