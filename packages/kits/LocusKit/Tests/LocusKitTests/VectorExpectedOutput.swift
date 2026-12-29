// VectorExpectedOutput.swift
// A vector case's expected output: the observations to assert in order.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

struct VectorExpectedOutput: Decodable {
    let observations: [Observation]
}
