// SubstrateErrorTextTests.swift
//
// The text each `SubstrateError` case renders to, pinned byte for byte
// against the Rust `impl Display for SubstrateError` (rust/src/verbs/substrate_error/substrate_error_display.rs), so
// both ports render one error the same way.
//
// Rendering rules the literals follow:
//   - a RowState prints as its PascalCase case name (Active, Pending, ...),
//     the way Rust's derived Debug prints it. It is not RowState.description,
//     which is lowercase.
//   - a RowId prints as Rust's Debug of `RowId(u128)`: "RowId(" followed by
//     the decimal of the UUID's 16 bytes read big-endian as an unsigned
//     128-bit integer, followed by ")".
//
// Each test below has a Rust twin with the same name in snake_case, in
// rust/tests/substrate_error_text.rs. proposalRequiredText,
// nonProposalCannotUseProposalVerbText and renderingSurfacesAgree are
// Swift-only: Rust has no such cases, and renderingSurfacesAgree covers the
// Swift error surfaces (description, errorDescription, localizedDescription),
// so it has no Rust twin.

import Foundation
import Testing
import SubstrateTypes
@testable import SubstrateLib

/// Developer-facing error descriptions, not UI text. They are ASCII literals
/// and are not localized (the localization rule).
@Suite("SubstrateError text (cross-port parity)")
struct SubstrateErrorTextTests {

    @Test func invalidStateTransitionText() {
        let e = SubstrateError.invalidStateTransition(from: .active, to: .tombstoned, verb: "mutate")
        #expect(String(describing: e) == "invalid transition Active --mutate--> Tombstoned")
    }

    @Test func invalidStateTransitionStateNames() {
        // One row per RowState case. The expected text is written out as literals,
        // not built from RowState's own names, so the rendered text is checked
        // against fixed strings.
        let cases: [(state: RowState, expected: String)] = [
            (.active,     "invalid transition Active --v--> Active"),
            (.pending,    "invalid transition Pending --v--> Pending"),
            (.contested,  "invalid transition Contested --v--> Contested"),
            (.accepted,   "invalid transition Accepted --v--> Accepted"),
            (.superseded, "invalid transition Superseded --v--> Superseded"),
            (.decayed,    "invalid transition Decayed --v--> Decayed"),
            (.withdrawn,  "invalid transition Withdrawn --v--> Withdrawn"),
            (.expired,    "invalid transition Expired --v--> Expired"),
            (.rejected,   "invalid transition Rejected --v--> Rejected"),
            (.tombstoned, "invalid transition Tombstoned --v--> Tombstoned"),
        ]
        for (state, expected) in cases {
            let e = SubstrateError.invalidStateTransition(from: state, to: state, verb: "v")
            #expect(String(describing: e) == expected)
        }
    }

    @Test func missingLatticeAnchorText() {
        #expect(String(describing: SubstrateError.missingLatticeAnchor)
            == "missing lattice anchor (I-16)")
    }

    @Test func invalidNounTypeText() {
        #expect(String(describing: SubstrateError.invalidNounType) == "invalid noun type")
    }

    @Test func rowNotFoundText() {
        let id = UUID(uuidString: "01234567-89AB-CDEF-0000-000000000001")!
        #expect(String(describing: SubstrateError.rowNotFound(id))
            == "row not found: RowId(1512366075204170928967596825190072321)")
    }

    @Test func rowIdBoundsText() {
        // The all-zero id is the smallest RowId and the all-ones id is the largest.
        let zero = UUID(uuidString: "00000000-0000-0000-0000-000000000000")!
        let max = UUID(uuidString: "FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF")!
        #expect(String(describing: SubstrateError.rowNotFound(zero))
            == "row not found: RowId(0)")
        #expect(String(describing: SubstrateError.rowNotFound(max))
            == "row not found: RowId(340282366920938463463374607431768211455)")
    }

    @Test func forbiddenStateCombinationText() {
        let reason = "S-4: accepted row must have sensitivity <= elevated"
        #expect(String(describing: SubstrateError.forbiddenStateCombination(reason))
            == "forbidden combination: S-4: accepted row must have sensitivity <= elevated")
    }

    @Test func alreadyTombstonedText() {
        let id = UUID(uuidString: "01234567-89AB-CDEF-0000-000000000001")!
        #expect(String(describing: SubstrateError.alreadyTombstoned(id))
            == "row already tombstoned: RowId(1512366075204170928967596825190072321)")
    }

    @Test func proposalRequiredText() {
        #expect(String(describing: SubstrateError.proposalRequired) == "proposal required")
    }

    @Test func nonProposalCannotUseProposalVerbText() {
        #expect(String(describing: SubstrateError.nonProposalCannotUseProposalVerb)
            == "non-proposal row cannot use a proposal verb")
    }

    @Test func counterExhaustedText() {
        let error = SubstrateError.counterExhausted(.counterExhausted)
        let expected = "audit stamp refused: HLC counter exhausted: no representable successor stamp"
        #expect(error.description == expected)
        #expect("\(error)" == expected)
        #expect((error as Error).localizedDescription == expected)
    }

    @Test func counterExhaustedWireLengthText() {
        let error = SubstrateError.counterExhausted(.invalidWireLength(3))
        let expected = "audit stamp refused: HLC wire length must be 16, got 3"
        #expect(error.description == expected)
        #expect("\(error)" == expected)
        #expect((error as Error).localizedDescription == expected)
    }

    /// Every rendering surface of an error gives the same literal. Each surface
    /// is asserted on its own, so a surface that drifts fails its own assertion.
    @Test func renderingSurfacesAgree() {
        let cases: [(error: SubstrateError, literal: String)] = [
            (.missingLatticeAnchor, "missing lattice anchor (I-16)"),
            (.rowNotFound(UUID(uuidString: "01234567-89AB-CDEF-0000-000000000001")!),
             "row not found: RowId(1512366075204170928967596825190072321)"),
        ]
        for (error, literal) in cases {
            #expect("\(error)" == literal, "string interpolation of \(error)")
            #expect(String(describing: error) == literal, "String(describing:) of \(error)")
            // Runtime casts make missing conformances assertion failures, not compile errors.
            let erasedError: any Error = error
            #expect((erasedError as? any CustomStringConvertible)?.description == literal,
                    "description of \(error)")
            #expect((erasedError as? any LocalizedError)?.errorDescription == literal,
                    "errorDescription of \(error)")
            #expect((error as Error).localizedDescription == literal,
                    "localizedDescription of \(error)")
        }
    }
}
