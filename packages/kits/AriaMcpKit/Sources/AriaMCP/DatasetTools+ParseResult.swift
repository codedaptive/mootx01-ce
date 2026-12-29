// DatasetTools+ParseResult.swift
// The schema and rows a CSV or inline-rows parse produces.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension DatasetTools {

    /// Intermediate result from CSV or inline-rows import.
    struct ParseResult {
        let schema: DatasetSchema
        let rows: [[String: TypedValue]]
    }
}
