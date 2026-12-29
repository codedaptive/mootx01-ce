// VectorFile.swift
// The vector-file envelope LocusKitVectorsTests decodes.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// MARK: - Vector schema (Decodable mirror of the JSON)
//
// File-scope so the VectorRunner actor can name `VectorCase` in its
// `run(case:primitive:)` signature without crossing private scope.

/// Mirrors the test-vector-format format_version 1 envelope, plus
/// per-primitive `inputs` and `expected_output` whose internal
/// shape is operation-list / observation-list.
struct VectorFile: Decodable {
    let format_version: String
    let primitive: String
    let case_count: Int
    let cases: [VectorCase]
}
