import Foundation

extension ReasonDisplayTextTests {
    private struct DatabaseStateVectors: Decodable {
        let cases: [DatabaseStateRow]
    }

    struct DatabaseStateRow: Decodable, Sendable {
        let state: String
        let major: Int?
        let minor: Int?
        let expected: String
    }

    static var databaseStateRows: [DatabaseStateRow] {
        let path = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance")
            .appendingPathComponent("estate_database_state_display_vectors.json")
        do {
            let rows = try JSONDecoder().decode(DatabaseStateVectors.self, from: Data(contentsOf: path)).cases
            if !rows.isEmpty { return rows }
        } catch {
            return [DatabaseStateRow(state: "fixture error: \(error)", major: nil, minor: nil, expected: "")]
        }
        return [DatabaseStateRow(state: "empty fixture", major: nil, minor: nil, expected: "")]
    }
}
