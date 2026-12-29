// SensitivityOutboundTests+OutboundVector.swift
//
// The shared vector SensitivityOutboundTests reads, from
// `Tests/Conformance/sensitivity_ceiling_v1.json`.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

extension SensitivityOutboundTests {
    // MARK: - The shared vector

    struct OutboundVector: Decodable {
        /// A values-less case's stored row: none, a row with no bitmap, or its bitmap.
        enum Held: Decodable {
            case noRow
            case noBitmap
            case bits(Int64)

            init(from decoder: any Decoder) throws {
                let container = try decoder.singleValueContainer()
                if container.decodeNil() {
                    self = .noBitmap
                } else if let text = try? container.decode(String.self), text == "none" {
                    self = .noRow
                } else {
                    self = .bits(try container.decode(Int64.self))
                }
            }
        }
        struct Outbound: Decodable {
            let name: String
            let ceiling: Int
            let event: String
            let valuesless: Bool
            let sent: Int64?
            let held: Held
            let expect: String
        }
        struct RetractionID: Decodable {
            let name: String
            let idType: String
            let id: String?
            let expect: String
        }
        let tables: [String]
        let outbound: [Outbound]
        let retractionIDs: [RetractionID]

        static func load() throws -> OutboundVector {
            let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
                .deletingLastPathComponent().appendingPathComponent("Conformance/sensitivity_ceiling_v1.json")
            return try JSONDecoder().decode(OutboundVector.self, from: Data(contentsOf: url))
        }
    }
}
