import AriaMCPWire
import Foundation
import ServingLib

extension ResultComposer {
    // MARK: - S6 tabular rows (§11.9)

    /// Render the S6 dataset query surface. Values are display text, not an exact
    /// round-trip (see `s6QuoteIfNeeded`). The §11.1 `·`→`-` replacement NEVER applies.
    public static func renderS6Query(_ data: TabularQueryData) -> ComposedResult {
        let totalPart = data.total.map { " of \($0)" } ?? ""
        let header = """
dataset \(data.datasetID) "\(data.datasetName)": \
returned \(data.returned)\(totalPart) matching rows \
(limit \(data.limit), ordered by \(data.orderColumn) \(data.orderDirection))
"""
        let colHeader = data.columns.joined(separator: sep)
        var lines = [header, colHeader]
        for rowVals in data.rows {
            let fields = rowVals.map { v -> String in
                guard let v = v else { return "" }   // NULL = empty unquoted
                return s6EncodeCell(v)
            }
            lines.append(s6JoinRow(fields))
        }
        // Structured columns + rows for the capabilities block.
        let structuredCols: JSONValue = .array(data.columns.map { .string($0) })
        let structuredRows: JSONValue = .array(data.rows.map { row -> JSONValue in
            .array(row.map { v -> JSONValue in
                guard let v = v else { return .null }
                switch v {
                case .text(let s): return .string(s)
                case .integer(let i): return .integer(i)
                case .float(let d): return .double(d)
                case .bool(let b): return .bool(b)
                }
            })
        })
        let structured: JSONValue = .object([
            "columns": structuredCols,
            "rows": structuredRows,
        ])
        return ComposedResult(text: lines.joined(separator: "\n"),
                              structured: structured)
    }

    /// Render the S6 dataset stats surface.
    public static func renderS6Stats(_ data: TabularStatsData) -> ComposedResult {
        let header = """
dataset \(data.datasetID) "\(data.datasetName)": \
\(data.totalRows) rows, \(data.totalColumns) columns
"""
        var lines = [header]
        for col in data.columns {
            var parts = [col.name, "count=\(col.count)", "nulls=\(col.nulls)",
                         "distinct=\(col.distinct)"]
            if let min = col.min { parts.append("min=\(min)") }
            if let max = col.max { parts.append("max=\(max)") }
            if let mean = col.mean { parts.append("mean=\(mean)") }
            if let sd = col.stddev { parts.append("stddev=\(sd)") }
            lines.append(parts.joined(separator: sep))
        }
        return ComposedResult(text: lines.joined(separator: "\n"))
    }
}
