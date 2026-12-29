// Observation.swift
// One expected vector observation, decoded by hand from its `kind` discriminator
// the same way Op.swift decodes operations.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

enum Observation: Decodable {
    case captured(captureIndex: Int, expectContent: String, expectRoom: String, expectUDC: String, expectStateActive: Bool)
    case peeked(peekIndex: Int, found: Bool, expectContent: String?, expectStateActive: Bool?)
    case withdrew(withdrawIndex: Int)
    case recalled(expectCount: Int, expectFirstContent: String?)
    case recallPaged(expectTotal: Int, expectContents: [String])
    case tunnelAdded(id: String)
    case traversed(expectIds: [String])
    case kgFactAdded(id: String)
    case kgFactList(expectIds: [String])

    private enum Keys: String, CodingKey {
        case kind
        case captureIndex, peekIndex, withdrawIndex
        case expectContent, expectRoom, expectUDC, expectStateActive
        case found
        case expectCount, expectFirstContent
        case expectTotal, expectContents
        case id, expectIds
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        let kind = try c.decode(String.self, forKey: .kind)
        switch kind {
        case "captured":
            self = .captured(
                captureIndex: try c.decode(Int.self, forKey: .captureIndex),
                expectContent: try c.decode(String.self, forKey: .expectContent),
                expectRoom: try c.decode(String.self, forKey: .expectRoom),
                expectUDC: try c.decode(String.self, forKey: .expectUDC),
                expectStateActive: try c.decode(Bool.self, forKey: .expectStateActive))
        case "peeked":
            self = .peeked(
                peekIndex: try c.decode(Int.self, forKey: .peekIndex),
                found: try c.decode(Bool.self, forKey: .found),
                expectContent: try c.decodeIfPresent(String.self, forKey: .expectContent),
                expectStateActive: try c.decodeIfPresent(Bool.self, forKey: .expectStateActive))
        case "withdrew":
            self = .withdrew(withdrawIndex: try c.decode(Int.self, forKey: .withdrawIndex))
        case "recalled":
            self = .recalled(
                expectCount: try c.decode(Int.self, forKey: .expectCount),
                expectFirstContent: try c.decodeIfPresent(String.self, forKey: .expectFirstContent))
        case "recallPaged":
            self = .recallPaged(
                expectTotal: try c.decode(Int.self, forKey: .expectTotal),
                expectContents: try c.decode([String].self, forKey: .expectContents))
        case "tunnelAdded":
            self = .tunnelAdded(id: try c.decode(String.self, forKey: .id))
        case "traversed":
            self = .traversed(expectIds: try c.decode([String].self, forKey: .expectIds))
        case "kgFactAdded":
            self = .kgFactAdded(id: try c.decode(String.self, forKey: .id))
        case "kgFactList":
            self = .kgFactList(expectIds: try c.decode([String].self, forKey: .expectIds))
        default:
            throw DecodingError.dataCorruptedError(
                forKey: .kind, in: c,
                debugDescription: "unknown observation kind: \(kind)")
        }
    }
}
