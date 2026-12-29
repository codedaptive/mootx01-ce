// ServeResidencyTests.swift
//
// Functional tests for ServeResidency: the parse of the operator's
// MOOTX01_RESIDENCY value into a residency hint plus a resident-index budget,
// and the apply of that budget to a ResidentMemoryLedger.
//
// Why this exists: SynapseKit's VectorStore charges the process-wide
// `ResidentMemoryLedger.shared` for float-index admission, and EstateConfiguration
// carries no budget. A serve that parsed the budget and never applied it would
// ignore the operator's cap without saying so.
// The budget has to reach the ledger, once, at startup.
//
// Four groups:
//   (a) parse: accepted values map to the expected (hint, budget) with no warning.
//   (b) parse: refused values fall back to ram-resident / 25% of RAM and carry
//       the operator-facing refusal line, verbatim, naming the raw value.
//   (c) apply: the parsed budget lands on a PRIVATE ledger. These tests never
//       touch `ResidentMemoryLedger.shared`: it is process-global, and another
//       suite's assertion would see this suite's cap.
//   (d) startup-once: a source-text guard over ServeCommand.swift. ServeCommand
//       lives in the executable target, which a test target cannot import, so
//       the shape of `run` is checked on the source text (pattern: the source
//       guard in ServePortHuntTests).
//
// This file holds the suite and its vectors; groups (a)+(b) are in
// ServeResidencyTests+Parse.swift, (c) in +LedgerApply and (d) in +StartupOnceSource.

import Testing
import Foundation
import MootEstateOpen
import PersistenceKit

@Suite("ServeResidency — MOOTX01_RESIDENCY parse and ledger apply")
struct ServeResidencyTests {

    // MARK: - vectors

    /// One accepted input and the (hint, budget) it must parse to.
    struct AcceptedVector: Sendable, CustomTestStringConvertible {
        let raw: String
        let hint: ResidencyHint
        let budget: ResidentIndexBudget
        var testDescription: String { "\"\(raw)\"" }
    }

    /// The default every refusal and every plain "ram" resolves to: a quarter of
    /// physical memory (the same default the shared ledger starts with).
    static let defaultBudget = ResidentIndexBudget.systemFraction(0.25)

    static let acceptedVectors: [AcceptedVector] = [
        AcceptedVector(raw: "", hint: .ramResident, budget: defaultBudget),
        // Case-insensitive: the grammar lowercases before matching.
        AcceptedVector(raw: "RAM", hint: .ramResident, budget: defaultBudget),
        AcceptedVector(raw: "Disk", hint: .diskBacked, budget: defaultBudget),
        AcceptedVector(raw: "ram:unbounded", hint: .ramResident, budget: .unbounded),
        AcceptedVector(raw: "ram:50%", hint: .ramResident, budget: .systemFraction(0.5)),
        AcceptedVector(raw: "ram:100%", hint: .ramResident, budget: .systemFraction(1.0)),
        AcceptedVector(raw: "ram:512mb", hint: .ramResident, budget: .bytes(536_870_912)),
        AcceptedVector(raw: "ram:2GB", hint: .ramResident, budget: .bytes(2_147_483_648)),
        // The largest mebibyte count whose byte product still fits in Int:
        // (2^43 - 1) MiB = 2^63 - 2^20 bytes = Int.max - 1_048_575. One more
        // mebibyte (2^43) is 2^63, which overflows and is refused below.
        AcceptedVector(raw: "ram:8796093022207mb", hint: .ramResident,
                       budget: .bytes(9_223_372_036_853_727_232)),
    ]

    /// Which refusal line a rejected input must produce.
    enum Refusal: Sendable {
        case percentage
        case mebibyte
        case gibibyte
        case unrecognised

        /// The phrase every operator-facing line of this kind carries.
        var fragment: String {
            switch self {
            case .percentage: return "malformed percentage"
            case .mebibyte: return "malformed mebibyte"
            case .gibibyte: return "malformed gibibyte"
            case .unrecognised: return "is not recognised"
            }
        }

        /// The whole refusal line, character for character, with `raw` as the
        /// operator typed it. These are the strings `ServeResidency.parse` returns
        /// as its warning and `ServeCommand` logs; operators and log scrapers
        /// match on them, so they must not drift.
        func line(for raw: String) -> String {
            switch self {
            case .percentage:
                return "mootx01 serve: MOOTX01_RESIDENCY='\(raw)' has a malformed percentage "
                    + "(must be a positive integer from 1 to 100); "
                    + "falling back to ram-resident with the default 25% budget."
            case .mebibyte:
                return "mootx01 serve: MOOTX01_RESIDENCY='\(raw)' has a malformed mebibyte value "
                    + "(must be a positive integer); "
                    + "falling back to ram-resident with the default 25% budget."
            case .gibibyte:
                return "mootx01 serve: MOOTX01_RESIDENCY='\(raw)' has a malformed gibibyte value "
                    + "(must be a positive integer); "
                    + "falling back to ram-resident with the default 25% budget."
            case .unrecognised:
                return "mootx01 serve: MOOTX01_RESIDENCY='\(raw)' is not recognised; "
                    + "expected one of: disk, ram, ram:<N>mb, ram:<N>gb, ram:<N>%, ram:unbounded. "
                    + "Falling back to ram-resident with the default 25% budget."
            }
        }
    }

    /// One refused input and the refusal it must produce.
    struct RefusedVector: Sendable, CustomTestStringConvertible {
        let raw: String
        let refusal: Refusal
        var testDescription: String { "\"\(raw)\"" }
    }

    static let refusedVectors: [RefusedVector] = [
        // Percentage: out of 1...100, or not a number.
        RefusedVector(raw: "ram:0%", refusal: .percentage),
        RefusedVector(raw: "ram:101%", refusal: .percentage),
        RefusedVector(raw: "ram:x%", refusal: .percentage),
        // Mebibytes: zero, negative, and a product above Int.max
        // (2^43 MiB = 2^63 bytes, one past the largest Int).
        RefusedVector(raw: "ram:0mb", refusal: .mebibyte),
        RefusedVector(raw: "ram:-1mb", refusal: .mebibyte),
        RefusedVector(raw: "ram:8796093022208mb", refusal: .mebibyte),
        // Gibibytes: zero, and a product above Int.max (2^33 GiB = 2^63 bytes).
        RefusedVector(raw: "ram:0gb", refusal: .gibibyte),
        RefusedVector(raw: "ram:8589934592gb", refusal: .gibibyte),
        // Unrecognised: unknown unit, unknown word, and "ram" followed by text
        // without the colon (the "ram:" prefix is what introduces a ceiling).
        RefusedVector(raw: "ram:5tb", refusal: .unrecognised),
        RefusedVector(raw: "fast", refusal: .unrecognised),
        RefusedVector(raw: "ramx", refusal: .unrecognised),
        // Mixed case: the warning must echo the value as typed, not lowercased.
        RefusedVector(raw: "RAM:0MB", refusal: .mebibyte),
        RefusedVector(raw: "Fast", refusal: .unrecognised),
    ]
}
