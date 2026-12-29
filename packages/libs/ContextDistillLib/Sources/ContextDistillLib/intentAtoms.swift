// intentAtoms.swift
// Port of the atom-building layer from distill_plus_converter.py.
//
// Public entry point:
//   intentAtoms(_:)       — mirrors _intent_atoms (two overloads)
// Its helpers (speakerTurns, structuredAtoms, reindexAtoms, normalizedTerms) each live in a file of the same name.
//
// Design rules:
//   - No regex engine; pattern matching lives in the hand-written scanners (finditer.swift and its scanners).
//   - Index unit: unicodeScalars (code points), the same unit as Python str indices.
//   - Integer division: Python `//` floors; Swift `/` matches it on the non-negative operands used here.
//   - No Date(), no randomness. Pure functions.
//
// Over the line limit: intentAtoms is one function carrying the whole atom-selection recipe; it is kept whole.

import Foundation

// MARK: - intentAtoms

/// Builds atoms, hard IDs, coverage IDs, unsupported shapes, and mode for `source`.
///
/// This is the main entry point, mirroring Python's ``_intent_atoms``.
///
/// - Parameter scalars: The full source string as a Unicode scalar array.
/// - Returns: An ``IntentAtomsResult`` with all atoms and classification metadata.
public func intentAtoms(
    _ scalars: [Unicode.Scalar],
    peerDialogue: Bool = false
) -> IntentAtomsResult {

    // --- embedded-transcript path ---
    let embeddedFacts = embeddedUserFactAtoms(scalars)
    if !embeddedFacts.isEmpty {
        let hard = Set(embeddedFacts.filter(\.hardRequired).map(\.atomID))
        // Mirror Python: mode_details dict for embedded-transcript.
        let extras: [String: Any] = [
            "embedded_user_fact_count": hard.count,
            "embedded_assistant_turn_count": embeddedFacts.filter { $0.kind == "embedded-assistant-turn" }.count,
            "embedded_context_line_count": embeddedFacts.filter { $0.kind == "embedded-context-line" }.count,
            "embedded_line_prefix_count": embeddedFacts.filter { $0.kind == "embedded-line-prefix" }.count,
        ]
        return IntentAtomsResult(
            atoms: embeddedFacts,
            hardIDs: hard,
            coverageIDs: [],
            unsupported: [],
            mode: "embedded-transcript",
            modeExtras: extras
        )
    }

    let turns = speakerTurns(scalars)

    // --- document-exchange path ---
    if let exchange = findDocumentExchange(scalars: scalars, turns: turns) {
        let (requestTurn, documentStart, answerTurn) = exchange
        var atoms: [IntentAtom] = []
        let request = appendExactAtom(
            &atoms, scalars: scalars,
            start: requestTurn.start, end: requestTurn.firstLineEnd,
            kind: "operative-request", speaker: requestTurn.speaker,
            hardRequired: true
        )
        let (docAtoms, unsupported) = structuredAtoms(scalars, start: documentStart, stop: answerTurn.start)
        atoms.append(contentsOf: reindexAtoms(docAtoms, offset: atoms.count))

        let queryText = scalarsToString(Array(scalars[requestTurn.bodyStart ..< requestTurn.firstLineEnd]))
        let query = queryTerms(queryText)
        let documentIDs = Set(atoms.filter { documentStart <= $0.start && $0.start < answerTurn.start }.map(\.atomID))
        var coverage = Set<Int>()
        for term in query.sorted() {
            if let best = atoms.filter({
                documentIDs.contains($0.atomID) && $0.kind != "heading"
                && atomTerms($0).contains(term)
            }).min(by: {
                $0.text.utf8.count != $1.text.utf8.count
                    ? $0.text.utf8.count < $1.text.utf8.count
                    : $0.start < $1.start
            }) {
                coverage.insert(best.atomID)
            }
        }
        // Mirror Python: protected_document_structure check (any structured atom in document).
        let protectedDocument = docAtoms.contains { atom in
            ["fenced-code", "indented-code", "table", "diagram", "list-item",
             "unsupported-unclosed-fence", "unsupported-oversized-unstructured"].contains(atom.kind)
        }
        // Mirror Python: derived_answer_omitted dict for document-exchange mode.
        let derivedAnswerOmitted: [String: Any] = [
            "start": answerTurn.start,
            "end": answerTurn.end,
            "speaker": answerTurn.speaker,
            "reason": "generated-transform-not-source-evidence",
        ]
        let extras: [String: Any] = [
            "query_terms": query.sorted(),
            "protected_document_structure": protectedDocument,
            "derived_answer_omitted": derivedAnswerOmitted,
        ]
        return IntentAtomsResult(
            atoms: atoms,
            hardIDs: [request.atomID],
            coverageIDs: coverage,
            unsupported: unsupported,
            mode: "document-exchange",
            modeExtras: extras
        )
    }

    // --- named-peer dialogue path (v23.2 attributed prose) ---
    if peerDialogue {
        let peerTurns = peerSpeakerTurns(scalars)
        if !peerTurns.isEmpty {
            var atoms: [IntentAtom] = []
            var unsupported: [String] = []
            var discardedTurns: [[String: Any]] = []

            for turn in peerTurns {
                let body = turnBody(scalars: scalars, turn: turn)
                let bodyScalars = Array(body.unicodeScalars)
                let turnFiller = turnFillerREFinditer(bodyScalars)
                let greetingOnly = greetingOnlyREFinditer(bodyScalars)
                let dialogueFiller = dialogueFillerOnlyREFinditer(bodyScalars)
                let isFiller = body.isEmpty
                    || (turnFiller.first?.start == 0 && turnFiller.first?.end == bodyScalars.count)
                    || (greetingOnly.first?.start == 0 && greetingOnly.first?.end == bodyScalars.count)
                    || (dialogueFiller.first?.start == 0 && dialogueFiller.first?.end == bodyScalars.count)

                if isFiller {
                    discardedTurns.append([
                        "speaker": turn.speaker,
                        "start": turn.start,
                        "reason": "filler",
                    ])
                    continue
                }

                let prefix = appendExactAtom(
                    &atoms, scalars: scalars,
                    start: turn.start, end: turn.bodyStart,
                    kind: "peer-speaker-prefix", speaker: turn.speaker
                )
                let (parts, problems) = structuredAtoms(
                    scalars, start: turn.bodyStart, stop: turn.end)
                unsupported.append(contentsOf: problems)

                if parts.isEmpty {
                    appendExactAtom(
                        &atoms, scalars: scalars,
                        start: turn.bodyStart, end: turn.end,
                        kind: "peer-dialogue-turn", speaker: turn.speaker,
                        dependencies: [prefix.atomID]
                    )
                    continue
                }

                let baseID = atoms.count
                for part in parts {
                    var dependencies = [prefix.atomID]
                    for dependency in part.dependencies.map({ baseID + $0 })
                        where !dependencies.contains(dependency) {
                        dependencies.append(dependency)
                    }
                    appendExactAtom(
                        &atoms, scalars: scalars,
                        start: part.start, end: part.end,
                        kind: "peer-\(part.kind)", speaker: turn.speaker,
                        dependencies: dependencies
                    )
                }
            }

            if atoms.contains(where: { $0.kind != "peer-speaker-prefix" }) {
                let extras: [String: Any] = [
                    "peer_speakers": Set(peerTurns.map(\.speaker)).sorted(),
                    "peer_turn_count": peerTurns.count,
                    "discarded_turns": discardedTurns,
                ]
                return IntentAtomsResult(
                    atoms: atoms,
                    hardIDs: [],
                    coverageIDs: [],
                    unsupported: Array(Set(unsupported)).sorted(),
                    mode: "peer-dialogue",
                    modeExtras: extras
                )
            }
        }
    }

    // --- genuine-dialogue path ---
    if turns.count >= 2 {
        var atoms: [IntentAtom] = []
        var hard = Set<Int>()
        var coverage = Set<Int>()
        var unsupported: [String] = []
        var turnAtomIDs: [Int: [Int]] = [:]
        var consumedAnswers = Set<Int>()
        // Mirror Python: track non-substantive user turns for mode_details.discarded_turns.
        var discardedTurns: [[String: Any]] = []

        let substantiveUserIndexes = turns.indices.filter {
            knownUserSpeakers.contains(turns[$0].speaker)
            && substantiveTurn(scalars: scalars, turn: turns[$0])
        }
        let lastSubstantiveUser = substantiveUserIndexes.last

        if turns[0].start > 0 {
            let prefixStr = scalarsToString(Array(scalars[0 ..< turns[0].start]))
            if !prefixStr.unicodeScalars.allSatisfy(isPythonWhitespace) {
                let a = appendExactAtom(
                    &atoms, scalars: scalars, start: 0, end: turns[0].start,
                    kind: "dialogue-prefix-context", hardRequired: true
                )
                hard.insert(a.atomID)
            }
        }

        for (index, turn) in turns.enumerated() {
            guard knownUserSpeakers.contains(turn.speaker) else { continue }
            // Mirror Python: non-substantive user turns are discarded (filler).
            guard substantiveTurn(scalars: scalars, turn: turn) else {
                discardedTurns.append([
                    "speaker": turn.speaker,
                    "start": turn.start,
                    "reason": "filler",
                ])
                continue
            }

            var dependencies: [Int] = []
            let userBody = turnBody(scalars: scalars, turn: turn)
            let userBodySc = Array(userBody.unicodeScalars)

            // Mirror Python: POLARITY_ONLY_RE fullmatch, 160-byte context, 280-byte transform.
            if index > 0 {
                let contextTurn = turns[index - 1]
                let contextBody = turnBody(scalars: scalars, turn: contextTurn)

                let polarityOnly: Bool = {
                    let matches = polarityOnlyREFinditer(userBodySc)
                    return !matches.isEmpty && matches[0].start == 0 && matches[0].end == userBodySc.count
                }()
                let contextNeeded: Bool = {
                    if polarityOnly { return true }
                    if userBody.utf8.count <= 160 && contextBody.contains("?") { return true }
                    // TRANSFORM_FOLLOWUP_RE.search(user_body) — search anywhere.
                    if userBody.utf8.count <= 280 && !transformFollowupREFinditer(userBodySc).isEmpty { return true }
                    return false
                }()

                if contextNeeded && knownAnswerSpeakers.contains(contextTurn.speaker)
                    && substantiveTurn(scalars: scalars, turn: contextTurn) {
                    if turnAtomIDs[index - 1] == nil {
                        let (ids, problems) = appendAnswerSubatoms(
                            &atoms, scalars: scalars, turn: contextTurn, dependencies: [])
                        unsupported.append(contentsOf: problems)
                        turnAtomIDs[index - 1] = ids
                    }
                    hard.formUnion(turnAtomIDs[index - 1]!)
                    dependencies = turnAtomIDs[index - 1]!
                }
            }

            let userAtom = appendExactAtom(
                &atoms, scalars: scalars, start: turn.start, end: turn.end,
                kind: "substantive-user-turn", speaker: turn.speaker,
                dependencies: dependencies, hardRequired: true
            )
            turnAtomIDs[index] = [userAtom.atomID]
            hard.insert(userAtom.atomID)

            var answerIndexes: [Int] = []
            for answerIndex in (index + 1) ..< turns.count {
                let at = turns[answerIndex]
                if knownUserSpeakers.contains(at.speaker) { break }
                if !consumedAnswers.contains(answerIndex)
                    && knownAnswerSpeakers.contains(at.speaker)
                    && substantiveTurn(scalars: scalars, turn: at) {
                    answerIndexes.append(answerIndex)
                }
            }

            // Mirror Python: active_answer uses REVISION_MARKER_RE.search (not TRANSFORM_FOLLOWUP_RE).
            // OPERATIVE_RE.match is anchored at ^ — operativeREFinditer handles that.
            let activeAnswer: Bool = {
                guard index == lastSubstantiveUser else { return false }
                if userBody.contains("?") { return true }
                if !operativeREFinditer(userBodySc).isEmpty { return true }
                if !revisionMarkerREFinditer(userBodySc).isEmpty { return true }
                return false
            }()

            for pairedAnswerIndex in answerIndexes {
                let at = turns[pairedAnswerIndex]
                if turnAtomIDs[pairedAnswerIndex] == nil {
                    let (ids, problems) = appendAnswerSubatoms(
                        &atoms, scalars: scalars, turn: at,
                        dependencies: [userAtom.atomID])
                    unsupported.append(contentsOf: problems)
                    turnAtomIDs[pairedAnswerIndex] = ids
                }
                let answerIDs = turnAtomIDs[pairedAnswerIndex]!
                coverage.formUnion(answerCoverageIDs(atoms: atoms, answerIDs: answerIDs))
                if activeAnswer {
                    hard.formUnion(distinctAnswerIDs(atoms: atoms, answerIDs: answerIDs))
                }
                consumedAnswers.insert(pairedAnswerIndex)
            }
        }

        for (index, turn) in turns.enumerated() {
            if turnAtomIDs[index] == nil
                && knownAnswerSpeakers.contains(turn.speaker)
                && substantiveTurn(scalars: scalars, turn: turn) {
                let (ids, problems) = appendAnswerSubatoms(
                    &atoms, scalars: scalars, turn: turn, dependencies: [])
                unsupported.append(contentsOf: problems)
                turnAtomIDs[index] = ids
            }
        }

        if !atoms.isEmpty {
            let extras: [String: Any] = ["discarded_turns": discardedTurns]
            return IntentAtomsResult(
                atoms: atoms,
                hardIDs: hard,
                coverageIDs: coverage,
                unsupported: unsupported.sorted(),
                mode: "genuine-dialogue",
                modeExtras: extras
            )
        }
    }

    // --- document path ---
    let (atoms, unsupported) = structuredAtoms(scalars)
    return IntentAtomsResult(
        atoms: atoms,
        hardIDs: [],
        coverageIDs: [],
        unsupported: unsupported,
        mode: "document",
        modeExtras: [:]
    )
}

/// Convenience: build intent atoms from a `String`.
public func intentAtoms(_ source: String) -> IntentAtomsResult {
    intentAtoms(Array(source.unicodeScalars))
}
