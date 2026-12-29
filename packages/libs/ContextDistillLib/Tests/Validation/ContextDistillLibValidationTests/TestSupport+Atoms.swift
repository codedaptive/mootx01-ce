// Atom identity key and per-bed check for the OracleConformance validation tests.

import Testing
import Foundation
@testable import ContextDistillLib

extension OracleConformanceTests {
    /// Tuple used as the atom identity key for subset checking.
    struct AtomKey: Hashable, CustomStringConvertible {
        let start: Int
        let end: Int
        let kind: String
        let speaker: String?  // nil when Python returns null

        var description: String {
            "[\(start)..\(end)] kind=\(kind) speaker=\(speaker ?? "nil")"
        }
    }
}

extension OracleConformanceTests {
    // MARK: - Shared helper

    func checkBed(_ bed: String) throws {
        let rows = loadOracleRows(bed: bed)

        var failures: [(drawerID: String, missing: [AtomKey])] = []

        for row in rows {
            let source = row.original
            let result = intentAtoms(source)
            let atomSet = Set(result.atoms.map {
                AtomKey(start: $0.start, end: $0.end, kind: $0.kind, speaker: $0.speaker)
            })

            // Parse selected_source_spans from rawJSON
            guard let spanDicts = row.rawJSON["selected_source_spans"] as? [[String: Any]] else {
                // Row has no selected_source_spans — skip (possible in incomplete oracle rows)
                continue
            }

            var missing: [AtomKey] = []
            for spanDict in spanDicts {
                guard let start = spanDict["start"] as? Int,
                      let end = spanDict["end"] as? Int,
                      let kind = spanDict["kind"] as? String else {
                    continue
                }
                // speaker can be nil (JSON null) or a String
                let speaker = spanDict["speaker"] as? String  // nil when null

                let key = AtomKey(start: start, end: end, kind: kind, speaker: speaker)
                if !atomSet.contains(key) {
                    missing.append(key)
                }
            }
            if !missing.isEmpty {
                failures.append((drawerID: row.drawerID, missing: missing))
            }
        }

        guard failures.isEmpty else {
            var msg = "\(bed): \(failures.count) row(s) with missing atoms:\n"
            for (drawerID, missing) in failures.prefix(5) {
                msg += "  \(drawerID): missing \(missing.count) span(s)\n"
                for key in missing.prefix(3) {
                    msg += "    \(key)\n"
                }
            }
            Issue.record(Comment(rawValue: msg))
            return
        }
    }
}
