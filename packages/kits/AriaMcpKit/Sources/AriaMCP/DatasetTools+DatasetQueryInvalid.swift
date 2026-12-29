// DatasetTools+DatasetQueryInvalid.swift
// The invalid-params error the v2 dataset query decoders throw.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    static func datasetQueryInvalid(_ reason: String) -> JSONRPCError {
        JSONRPCError(
            code: JSONRPCErrorCode.invalidParams,
            message: "moot_dataset_query: \(reason)")
    }
}
