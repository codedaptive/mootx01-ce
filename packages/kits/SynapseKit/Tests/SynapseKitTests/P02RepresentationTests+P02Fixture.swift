// P02RepresentationTests+P02Fixture.swift
//
// The shared P02 representation fixture of P02RepresentationTests (P02RepresentationTests.swift), read
// from GeniusLocusKit's fixture folder relative to this file's path.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import SynapseKit

struct P02Fixture: Decodable {
    struct Profile: Decodable { let name: String; let dimensions: Int; let kind: String; let payloadBytes: Int; let maximumAbsoluteError: Float }
    struct Source: Decodable { let id: String; let prefix: [Float] }
    struct Known: Decodable { let prefix: [Float]; let coefficients: [Int8]; let scale: Float }
    struct Replacement: Decodable { let sourceId: String; let oldPrefix: [Float]; let newPrefix: [Float] }
    /// Exact stored bytes for `storagePayload` over `knownQuantization.prefix`
    /// zero-extended to `dimensions`; every byte past `prefixHex` is zero.
    struct StoragePayloadCase: Decodable {
        let modelId: String; let dimensions: Int; let kind: String
        let prefixHex: String; let byteCount: Int; let scaleBits: UInt32?
    }
    let profiles: [Profile]
    let queryPrefix: [Float]
    let sources: [Source]
    let expectedRank: [String]
    let knownQuantization: Known
    let replacement: Replacement
    let storagePayload: [StoragePayloadCase]
    static func load() throws -> Self {
        let kits = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf:
            kits.appendingPathComponent("GeniusLocusKit/Tests/Fixtures/adr032033/P02-representations.json")))
    }
}
