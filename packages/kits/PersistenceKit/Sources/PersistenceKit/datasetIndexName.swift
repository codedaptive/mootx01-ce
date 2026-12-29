// datasetIndexName.swift
//
// The name of a secondary index on a dataset column (`DatasetStore`).

import Foundation

/// Derive the index name for a secondary index on a dataset column.
///
/// Pattern: `dsi_<uuid-no-hyphens>_<column>`. Both components are
/// alphanumeric/underscore — the result is a valid SQL identifier without
/// quoting. The column name MUST have already been validated before calling
/// this function.
public func datasetIndexName(_ id: UUID, column: String) -> String {
    let hex = id.uuidString.replacingOccurrences(of: "-", with: "").lowercased()
    return "dsi_\(hex)_\(column)"
}
