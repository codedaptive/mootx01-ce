// AtomLayerTests.swift
// Intent atom layer conformance.
//
//   AtomFixtureUnit — 5-row unit test: speakerTurns and structuredAtoms
//     output matches the frozen atoms-fixture-v22.json.
//
// The 509-row OracleConformance suite is in
// Tests/Validation/ContextDistillLibValidationTests/AtomLayerValidationTests.swift.

import Testing
import Foundation
@testable import ContextDistillLib

// MARK: - Fixture unit tests (5 rows from atoms-fixture-v22.json)

@Suite("AtomFixtureUnit")
struct AtomFixtureUnitTests {
    // MARK: speakerTurns unit tests

    /// Dialogue row (A1ADADBD): 55 speaker turns.
    @Test func dialogueSpeakerTurns() throws {
        let fixture = AtomFixtureUnitTests.loadFixture()
        guard let entry = fixture.first(where: { $0.shapePrimary == "dialogue" }) else {
            Issue.record("dialogue fixture entry not found"); return
        }
        let row = findOracleRow(drawerID: entry.drawerID)
        guard let row else { Issue.record("oracle row \(entry.drawerID) not found"); return }

        let turns = speakerTurns(row.original)

        #expect(turns.count == entry.speakerTurnsData.count,
            "dialogue: speakerTurns count \(turns.count) ≠ expected \(entry.speakerTurnsData.count)")

        for (i, (turn, expected)) in zip(turns, entry.speakerTurnsData).enumerated() {
            let eStart = expected["start"] as? Int ?? -1
            let eEnd = expected["end"] as? Int ?? -1
            let eFirstLineEnd = expected["first_line_end"] as? Int ?? -1
            let eBodyStart = expected["body_start"] as? Int ?? -1
            let eSpeaker = expected["speaker"] as? String ?? ""

            #expect(turn.start == eStart,
                "dialogue turn[\(i)].start \(turn.start) ≠ \(eStart)")
            #expect(turn.end == eEnd,
                "dialogue turn[\(i)].end \(turn.end) ≠ \(eEnd)")
            #expect(turn.firstLineEnd == eFirstLineEnd,
                "dialogue turn[\(i)].firstLineEnd \(turn.firstLineEnd) ≠ \(eFirstLineEnd)")
            #expect(turn.bodyStart == eBodyStart,
                "dialogue turn[\(i)].bodyStart \(turn.bodyStart) ≠ \(eBodyStart)")
            #expect(turn.speaker == eSpeaker,
                "dialogue turn[\(i)].speaker \(turn.speaker) ≠ \(eSpeaker)")
        }
    }

    /// Hybrid row (1A976AE7): 7 speaker turns.
    @Test func hybridSpeakerTurns() throws {
        let fixture = AtomFixtureUnitTests.loadFixture()
        guard let entry = fixture.first(where: { $0.shapePrimary == "hybrid" }) else {
            Issue.record("hybrid fixture entry not found"); return
        }
        let row = findOracleRow(drawerID: entry.drawerID)
        guard let row else { Issue.record("oracle row \(entry.drawerID) not found"); return }

        let turns = speakerTurns(row.original)

        #expect(turns.count == entry.speakerTurnsData.count,
            "hybrid: speakerTurns count \(turns.count) ≠ expected \(entry.speakerTurnsData.count)")

        for (i, (turn, expected)) in zip(turns, entry.speakerTurnsData).enumerated() {
            let eStart = expected["start"] as? Int ?? -1
            let eEnd = expected["end"] as? Int ?? -1
            #expect(turn.start == eStart, "hybrid turn[\(i)].start \(turn.start) ≠ \(eStart)")
            #expect(turn.end == eEnd, "hybrid turn[\(i)].end \(turn.end) ≠ \(eEnd)")
            let eSpeaker = expected["speaker"] as? String ?? ""
            #expect(turn.speaker == eSpeaker, "hybrid turn[\(i)].speaker \(turn.speaker) ≠ \(eSpeaker)")
        }
    }

    // MARK: structuredAtoms unit tests

    /// Timeline row (0277CF4B): 7 atoms, document mode.
    @Test func timelineStructuredAtoms() throws {
        let fixture = AtomFixtureUnitTests.loadFixture()
        guard let entry = fixture.first(where: { $0.shapePrimary == "timeline" }) else {
            Issue.record("timeline fixture entry not found"); return
        }
        let row = findOracleRow(drawerID: entry.drawerID)
        guard let row else { Issue.record("oracle row \(entry.drawerID) not found"); return }

        // structuredAtoms for the document-mode rows equals the atom list from _intent_atoms
        let result = intentAtoms(row.original)
        #expect(result.mode == entry.mode, "timeline mode \(result.mode) ≠ \(entry.mode)")
        #expect(result.atoms.count == entry.atoms.count,
            "timeline atoms \(result.atoms.count) ≠ \(entry.atoms.count)")

        for (i, (atom, expected)) in zip(result.atoms, entry.atoms).enumerated() {
            let eStart = expected["start"] as? Int ?? -1
            let eEnd = expected["end"] as? Int ?? -1
            let eKind = expected["kind"] as? String ?? ""
            #expect(atom.start == eStart, "timeline atom[\(i)].start \(atom.start) ≠ \(eStart)")
            #expect(atom.end == eEnd, "timeline atom[\(i)].end \(atom.end) ≠ \(eEnd)")
            #expect(atom.kind == eKind, "timeline atom[\(i)].kind \(atom.kind) ≠ \(eKind)")
        }
    }

    /// Entity-dense row (051A249C): 8 atoms, document mode.
    @Test func entityDenseStructuredAtoms() throws {
        let fixture = AtomFixtureUnitTests.loadFixture()
        guard let entry = fixture.first(where: { $0.shapePrimary == "entity_dense" }) else {
            Issue.record("entity_dense fixture entry not found"); return
        }
        let row = findOracleRow(drawerID: entry.drawerID)
        guard let row else { Issue.record("oracle row \(entry.drawerID) not found"); return }

        let result = intentAtoms(row.original)
        #expect(result.mode == entry.mode, "entity_dense mode \(result.mode) ≠ \(entry.mode)")
        #expect(result.atoms.count == entry.atoms.count,
            "entity_dense atoms \(result.atoms.count) ≠ \(entry.atoms.count)")

        for (i, (atom, expected)) in zip(result.atoms, entry.atoms).enumerated() {
            let eStart = expected["start"] as? Int ?? -1
            let eEnd = expected["end"] as? Int ?? -1
            let eKind = expected["kind"] as? String ?? ""
            #expect(atom.start == eStart, "entity_dense atom[\(i)].start \(atom.start) ≠ \(eStart)")
            #expect(atom.end == eEnd, "entity_dense atom[\(i)].end \(atom.end) ≠ \(eEnd)")
            #expect(atom.kind == eKind, "entity_dense atom[\(i)].kind \(atom.kind) ≠ \(eKind)")
        }
    }

    /// Prose row (6808659B): 2 atoms, document mode.
    @Test func proseStructuredAtoms() throws {
        let fixture = AtomFixtureUnitTests.loadFixture()
        guard let entry = fixture.first(where: { $0.shapePrimary == "prose" }) else {
            Issue.record("prose fixture entry not found"); return
        }
        let row = findOracleRow(drawerID: entry.drawerID)
        guard let row else { Issue.record("oracle row \(entry.drawerID) not found"); return }

        let result = intentAtoms(row.original)
        #expect(result.mode == entry.mode, "prose mode \(result.mode) ≠ \(entry.mode)")
        #expect(result.atoms.count == entry.atoms.count,
            "prose atoms \(result.atoms.count) ≠ \(entry.atoms.count)")
    }
}
