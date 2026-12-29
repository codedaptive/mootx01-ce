import AriaMCPWire
import Foundation

extension ResultComposer {
    // MARK: - S2 unranked memory rows (§11.5)

    /// Render the S2 memory-list surface (filing order, unranked).
    public static func renderS2Listing(
        wing: String, room: String, rows: [CandidateRowData]
    ) -> ComposedResult {
        let n = rows.count
        let header = "listing \(n) memories in \(wing) / \(room) — filing order, unranked"
        var lines: [String] = [header]
        lines.append(contentsOf: rows.map(renderS2Row))
        return ComposedResult(text: lines.joined(separator: "\n"))
    }

    /// Render the S2 empty listing header only.
    public static func renderEmptyS2Listing(wing: String, room: String) -> ComposedResult {
        return ComposedResult(
            text: "listing 0 memories in \(wing) / \(room) — filing order, unranked")
    }

    /// Render the S2 batch-get surface (request order, exactly one line per
    /// requested id in position; duplicates duplicate; not-found lines in place).
    ///
    /// Each entry is either a found CandidateRowData or a not-found UUID string
    /// (see `BatchGetEntry`).
    ///
    /// - Parameters:
    ///   - entries: per-position entries in request order; see BatchGetEntry.
    ///   - resolved: count of found rows (caller computes).
    ///   - requested: total number of requested ids.
    public static func renderS2BatchGet(
        entries: [BatchGetEntry], resolved: Int, requested: Int
    ) -> ComposedResult {
        let header = "resolved \(resolved) of \(requested) requested memories, in request order"
        var lines: [String] = [header]
        for entry in entries {
            switch entry {
            case .found(let row): lines.append(renderS2Row(row))
            case .notFound(let id): lines.append("not found: \(id)")
            }
        }
        return ComposedResult(text: lines.joined(separator: "\n"))
    }

    /// One entry in a S2 batch-get result (found row or not-found id).
    public enum BatchGetEntry: Sendable {
        case found(CandidateRowData)
        case notFound(String)
    }
}
