// VectorCase.swift
// One case of a LocusKit vector file.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

struct VectorCase: Decodable {
    let id: String
    let description: String
    let inputs: VectorInputs
    let expected_output: VectorExpectedOutput
}
