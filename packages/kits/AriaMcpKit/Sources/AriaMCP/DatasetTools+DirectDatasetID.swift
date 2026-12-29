// DatasetTools+DirectDatasetID.swift
// The dataset id argument the v2 query and stats lowers share.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    /// The `id` decoded by the shared argument decoder, so a bad id gets the
    /// same error every other UUID argument gets. The decoder refuses
    /// undeclared keys, so it reads a one-key object holding only `id`.
    static func directDatasetID(_ arguments: [String: JSONValue]) throws -> UUID {
        try AriaV2ArgumentDecoder(.object(["id": arguments["id"] ?? .null]), allowedKeys: ["id"])
            .requireUUID("id")
    }
}
