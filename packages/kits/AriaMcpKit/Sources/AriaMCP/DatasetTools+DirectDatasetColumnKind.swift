// DatasetTools+DirectDatasetColumnKind.swift
// The column kinds the v2 query path checks predicates against.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

extension DatasetTools {

    enum DirectDatasetColumnKind {
        case text
        case integer
        case float
        case bool
    }
}
