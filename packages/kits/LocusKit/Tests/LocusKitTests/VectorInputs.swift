// VectorInputs.swift
// A vector case's inputs: the operations to fire in order.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

struct VectorInputs: Decodable {
    let ops: [Op]
}
