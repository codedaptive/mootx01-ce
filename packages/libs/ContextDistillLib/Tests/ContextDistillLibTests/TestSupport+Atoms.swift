// Fixture loader and oracle-row finder for the AtomFixtureUnit tests.

import Foundation
@testable import ContextDistillLib

extension AtomFixtureUnitTests {
    // MARK: Fixture loader

    struct FixtureEntry {
        let drawerID: String
        let shapePrimary: String
        let mode: String
        let atoms: [[String: Any]]
        let hardIDs: [Int]
        let coverageIDs: [Int]
        let unsupported: [String]
        let speakerTurnsData: [[String: Any]]
    }

    static func loadFixture() -> [FixtureEntry] {
        guard let url = Bundle.module.url(
            forResource: "atoms-fixture-v22",
            withExtension: "json",
            subdirectory: "Vectors"
        ) else {
            preconditionFailure("AtomFixtureUnit: missing atoms-fixture-v22.json in Vectors/")
        }
        let data: Data
        do { data = try Data(contentsOf: url) }
        catch { preconditionFailure("AtomFixtureUnit: cannot read fixture: \(error)") }

        guard let arr = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] else {
            preconditionFailure("AtomFixtureUnit: malformed atoms-fixture-v22.json")
        }

        return arr.map { d in
            FixtureEntry(
                drawerID: d["drawer_id"] as? String ?? "",
                shapePrimary: d["shape_primary"] as? String ?? "",
                mode: d["mode"] as? String ?? "",
                atoms: d["atoms"] as? [[String: Any]] ?? [],
                hardIDs: d["hard_ids"] as? [Int] ?? [],
                coverageIDs: d["coverage_ids"] as? [Int] ?? [],
                unsupported: d["unsupported"] as? [String] ?? [],
                speakerTurnsData: d["speaker_turns"] as? [[String: Any]] ?? []
            )
        }
    }
}

extension AtomFixtureUnitTests {
    // MARK: - Oracle row finder

    /// Finds an oracle row by its drawerID prefix across all four beds.
    func findOracleRow(drawerID: String) -> OracleRow? {
        let prefix = drawerID.prefix(8).uppercased()
        for bed in ["debug7", "sample30", "locomo", "blind200"] {
            let rows = loadOracleRows(bed: bed)
            if let row = rows.first(where: { $0.drawerID.uppercased().hasPrefix(prefix) }) {
                return row
            }
        }
        return nil
    }
}
