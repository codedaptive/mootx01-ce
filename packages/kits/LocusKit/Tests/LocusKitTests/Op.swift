// Op.swift
// One vector operation, decoded from its `op` discriminator.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import LocusKit

// MARK: - Operation enum (Decodable)
//
// Hand-rolled coding so the JSON stays human-readable and so a new
// op or observation kind is a single `case` addition rather than a
// refactor. The discriminator key is `op` for inputs and `kind` for
// outputs, matching the JSON.

enum Op: Decodable {
    case capture(content: String, room: String, udc: String, addedBy: String, embeddingModelID: String)
    case peek(drawerIndex: Int)
    case withdraw(drawerIndex: Int, reason: String?)
    case recallAll(room: String)
    case recallPaged(room: String, pageSize: Int)
    case addTunnel(id: String,
                   sourceWing: String, sourceRoom: String,
                   targetWing: String, targetRoom: String,
                   label: String, addedBy: String, filedAtEpoch: TimeInterval)
    case tunnelsFromRoom(sourceWing: String, sourceRoom: String)
    case tunnelsFromWing(sourceWing: String)
    case tunnelsToWing(targetWing: String)
    case addKGFact(id: String, subject: String, predicate: String, object: String,
                   sourceDrawerIndex: Int, filedAtEpoch: TimeInterval)
    case kgFactsForDrawer(sourceDrawerIndex: Int)

    private enum Keys: String, CodingKey {
        case op, content, room, udc, addedBy, embeddingModelID
        case drawerIndex, reason, pageSize
        case id, sourceWing, sourceRoom, targetWing, targetRoom, label, filedAtEpoch
        case subject, predicate, object, sourceDrawerIndex
    }

    init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: Keys.self)
        let op = try c.decode(String.self, forKey: .op)
        switch op {
        case "capture":
            self = .capture(
                content: try c.decode(String.self, forKey: .content),
                room: try c.decode(String.self, forKey: .room),
                udc: try c.decode(String.self, forKey: .udc),
                addedBy: try c.decode(String.self, forKey: .addedBy),
                embeddingModelID: try c.decode(String.self, forKey: .embeddingModelID))
        case "peek":
            self = .peek(drawerIndex: try c.decode(Int.self, forKey: .drawerIndex))
        case "withdraw":
            self = .withdraw(
                drawerIndex: try c.decode(Int.self, forKey: .drawerIndex),
                reason: try c.decodeIfPresent(String.self, forKey: .reason))
        case "recallAll":
            self = .recallAll(room: try c.decode(String.self, forKey: .room))
        case "recallPaged":
            self = .recallPaged(
                room: try c.decode(String.self, forKey: .room),
                pageSize: try c.decode(Int.self, forKey: .pageSize))
        case "addTunnel":
            self = .addTunnel(
                id: try c.decode(String.self, forKey: .id),
                sourceWing: try c.decode(String.self, forKey: .sourceWing),
                sourceRoom: try c.decode(String.self, forKey: .sourceRoom),
                targetWing: try c.decode(String.self, forKey: .targetWing),
                targetRoom: try c.decode(String.self, forKey: .targetRoom),
                label: try c.decode(String.self, forKey: .label),
                addedBy: try c.decode(String.self, forKey: .addedBy),
                filedAtEpoch: try c.decode(TimeInterval.self, forKey: .filedAtEpoch))
        case "tunnelsFromRoom":
            self = .tunnelsFromRoom(
                sourceWing: try c.decode(String.self, forKey: .sourceWing),
                sourceRoom: try c.decode(String.self, forKey: .sourceRoom))
        case "tunnelsFromWing":
            self = .tunnelsFromWing(sourceWing: try c.decode(String.self, forKey: .sourceWing))
        case "tunnelsToWing":
            self = .tunnelsToWing(targetWing: try c.decode(String.self, forKey: .targetWing))
        case "addKGFact":
            self = .addKGFact(
                id: try c.decode(String.self, forKey: .id),
                subject: try c.decode(String.self, forKey: .subject),
                predicate: try c.decode(String.self, forKey: .predicate),
                object: try c.decode(String.self, forKey: .object),
                sourceDrawerIndex: try c.decode(Int.self, forKey: .sourceDrawerIndex),
                filedAtEpoch: try c.decode(TimeInterval.self, forKey: .filedAtEpoch))
        case "kgFactsForDrawer":
            self = .kgFactsForDrawer(
                sourceDrawerIndex: try c.decode(Int.self, forKey: .sourceDrawerIndex))
        default:
            throw DecodingError.dataCorruptedError(
                forKey: .op, in: c,
                debugDescription: "unknown op: \(op)")
        }
    }
}
