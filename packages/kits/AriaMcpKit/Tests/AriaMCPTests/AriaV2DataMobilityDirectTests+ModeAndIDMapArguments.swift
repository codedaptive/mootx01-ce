// AriaV2DataMobilityDirectTests+ModeAndIDMapArguments.swift: the mode argument's case and whitespace folding, and return_id_map acceptance.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
import VaultKit
@testable import AriaMCP

extension AriaV2DataMobilityDirectTests {
    // MARK: - mode case-insensitivity — reclassify_fdc and palace_import

    /// reclassify_fdc must accept mode values regardless of case.
    /// Fails if the decoder rejects "ALL" as an unknown value instead of
    /// normalising it to "all" before the enum match.
    @Test("reclassify_fdc accepts mode in any case")
    func reclassifyFdcModeIsCaseInsensitive() throws {
        let upper = try AriaV2DataMobilityRequest.decode(
            tool: "moot_reclassify_fdc", arguments: .object(["mode": .string("ALL")]))
        if case .reclassifyFDC(_, _, let mode, _) = upper {
            #expect(mode == "all", "uppercase ALL must normalise to all")
        } else {
            Issue.record("Expected .reclassifyFDC case")
        }

        let mixed = try AriaV2DataMobilityRequest.decode(
            tool: "moot_reclassify_fdc", arguments: .object(["mode": .string("SuspectOnly")]))
        if case .reclassifyFDC(_, _, let mode, _) = mixed {
            #expect(mode == "suspectOnly", "mixed-case SuspectOnly must normalise to suspectOnly")
        } else {
            Issue.record("Expected .reclassifyFDC case")
        }
    }

    /// palace_import must accept mode values regardless of case.
    /// Fails if the decoder rejects "BACKGROUND" as an unknown value instead of
    /// normalising it via lowercased() before the ImportMode init.
    @Test("palace_import accepts mode in any case")
    func palaceImportModeIsCaseInsensitive() throws {
        let upper = try AriaV2DataMobilityRequest.decode(
            tool: "moot_palace_import",
            arguments: .object([
                "palace_path": .string("/tmp/palace"),
                "mode": .string("BACKGROUND"),
            ]))
        if case .palaceImport(_, let mode, _, _) = upper {
            #expect(mode == .background, "uppercase BACKGROUND must decode to .background")
        } else {
            Issue.record("Expected .palaceImport case")
        }

        let mixedFg = try AriaV2DataMobilityRequest.decode(
            tool: "moot_palace_import",
            arguments: .object([
                "palace_path": .string("/tmp/palace"),
                "mode": .string("Foreground"),
            ]))
        if case .palaceImport(_, let mode, _, _) = mixedFg {
            #expect(mode == .foreground, "mixed-case Foreground must decode to .foreground")
        } else {
            Issue.record("Expected .palaceImport case")
        }
    }

    /// reclassify_fdc must strip surrounding whitespace before the case-fold,
    /// so a caller sending "ALL " (with trailing space) is accepted.
    /// Fails if the decoder lowercases before trimming — "all " would not
    /// match any enum case and produce an unknown-value error.
    @Test("reclassify_fdc trims whitespace from mode")
    func reclassifyFdcModeTrimIsAccepted() throws {
        let withTrailingSpace = try AriaV2DataMobilityRequest.decode(
            tool: "moot_reclassify_fdc",
            arguments: .object(["mode": .string("ALL ")]))
        if case .reclassifyFDC(_, _, let mode, _) = withTrailingSpace {
            #expect(mode == "all", "\"ALL \" with trailing space must normalise to \"all\"")
        } else {
            Issue.record("Expected .reclassifyFDC case")
        }

        let withLeadingSpace = try AriaV2DataMobilityRequest.decode(
            tool: "moot_reclassify_fdc",
            arguments: .object(["mode": .string(" SuspectOnly")]))
        if case .reclassifyFDC(_, _, let mode, _) = withLeadingSpace {
            // Canonical form: trim → "SuspectOnly", lowercase → "suspectonly", match → "suspectOnly"
            #expect(mode == "suspectOnly", "\" SuspectOnly\" with leading space must normalise to canonical \"suspectOnly\"")
        } else {
            Issue.record("Expected .reclassifyFDC case")
        }
    }

    /// palace_import must strip surrounding whitespace before the case-fold,
    /// so a caller sending "BACKGROUND " (with trailing space) is accepted.
    @Test("palace_import trims whitespace from mode")
    func palaceImportModeTrimIsAccepted() throws {
        let withTrailingSpace = try AriaV2DataMobilityRequest.decode(
            tool: "moot_palace_import",
            arguments: .object([
                "palace_path": .string("/tmp/palace"),
                "mode": .string("BACKGROUND "),
            ]))
        if case .palaceImport(_, let mode, _, _) = withTrailingSpace {
            #expect(mode == .background, "\"BACKGROUND \" with trailing space must decode to .background")
        } else {
            Issue.record("Expected .palaceImport case")
        }

        let withLeadingSpace = try AriaV2DataMobilityRequest.decode(
            tool: "moot_palace_import",
            arguments: .object([
                "palace_path": .string("/tmp/palace"),
                "mode": .string(" Foreground"),
            ]))
        if case .palaceImport(_, let mode, _, _) = withLeadingSpace {
            #expect(mode == .foreground, "\" Foreground\" with leading space must decode to .foreground")
        } else {
            Issue.record("Expected .palaceImport case")
        }
    }

    // MARK: - return_id_map — decoder must accept the key without rejection

    /// moot_json_import must accept return_id_map without an unknown-key error.
    /// Fails if the allowedKeys set on the decoder does not include "return_id_map",
    /// which would cause a -32602 error for any caller supplying the key.
    @Test("moot_json_import accepts return_id_map without error")
    func jsonImportReturnIDMapIsAccepted() throws {
        // true path: key is present and true
        let withMap = try AriaV2DataMobilityRequest.decode(
            tool: "moot_json_import",
            arguments: .object([
                "path": .string("/tmp/seed.json"),
                "return_id_map": .bool(true),
            ]))
        if case .jsonImport(_, _, let returnIDMap, _) = withMap {
            #expect(returnIDMap == true, "return_id_map:true must set returnIDMap to true")
        } else {
            Issue.record("Expected .jsonImport case")
        }

        // false path: key is present and false
        let withoutMap = try AriaV2DataMobilityRequest.decode(
            tool: "moot_json_import",
            arguments: .object([
                "path": .string("/tmp/seed.json"),
                "return_id_map": .bool(false),
            ]))
        if case .jsonImport(_, _, let returnIDMap, _) = withoutMap {
            #expect(returnIDMap == false, "return_id_map:false must set returnIDMap to false")
        } else {
            Issue.record("Expected .jsonImport case")
        }

        // absent path: defaults to false
        let absent = try AriaV2DataMobilityRequest.decode(
            tool: "moot_json_import",
            arguments: .object(["path": .string("/tmp/seed.json")]))
        if case .jsonImport(_, _, let returnIDMap, _) = absent {
            #expect(returnIDMap == false, "absent return_id_map must default to false")
        } else {
            Issue.record("Expected .jsonImport case")
        }
    }
}
