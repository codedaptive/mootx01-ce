import Foundation
import Testing
@testable import LocusKit

/// The stored drawer `content_fingerprint` bytes, pinned by the shared vector
/// `Tests/Conformance/drawer_fingerprint_v1.json`. The estate UUID and the
/// lineage are hashed in uppercase hyphenated form (Swift `uuidString`), so a
/// drawer stored by either port carries the same fingerprint (LOCUSKIT_SPEC
/// § 5 B-7c). Every case but the digits-only control carries hex letters in
/// its UUIDs; the control shows the bytes do not hinge on letters alone.
@Suite("Drawer fingerprint conformance", .scratchDirectory)
struct DrawerFingerprintConformanceTests {
    struct Vector: Decodable {
        struct Case: Decodable {
            let name: String
            let estateUUID: String
            let seedText: String
            let lineageID: String
            let adjectiveBitmap: Int64
            let operationalBitmap: Int64
            let provenance: Int64
            let udcCode: String
            let wikidataQID: String?
            let eventTimeMs: Int64
            let fingerprintHex: String
        }
        let format: String
        let cases: [Case]
    }

    static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/drawer_fingerprint_v1.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    static func hex(_ bytes: [UInt8]) -> String { bytes.map { String(format: "%02x", $0) }.joined() }

    /// The drawer of one case: only the fields the fingerprint reads are set.
    static func drawer(_ item: Vector.Case) throws -> Drawer {
        let lineage = try #require(UUID(uuidString: item.lineageID), "\(item.name): lineage")
        let eventTime = Date(timeIntervalSince1970: TimeInterval(item.eventTimeMs) / 1000)
        return Drawer(content: "conformance", parentNodeId: "parent", addedBy: "conformance",
                      filedAt: eventTime, eventTime: eventTime, embeddingModelID: "m",
                      provenance: item.provenance, adjectiveBitmap: item.adjectiveBitmap,
                      operationalBitmap: item.operationalBitmap, lineageID: lineage,
                      udcCode: item.udcCode, wikidataQID: item.wikidataQID)
    }

    @Test("every case's estate UUID is hashed as its uppercase uuidString and the drawer hashes to the vector bytes")
    func everyCaseHashesToTheVectorBytes() throws {
        let vector = try Self.vector()
        #expect(vector.format == "drawer-fingerprint-v1")
        #expect(vector.cases.count == 3)
        for item in vector.cases {
            let estate = try #require(UUID(uuidString: item.estateUUID), "\(item.name): estate")
            #expect(estate.uuidString == item.seedText, "\(item.name): seed text")
            let families = EstateFingerprintFamilies(estateUUID: estate.uuidString)
            let computed = Self.hex(families.fingerprint(of: try Self.drawer(item)).toBytes())
            #expect(computed == item.fingerprintHex, "\(item.name): computed \(computed)")
        }
    }

    @Test("hashing the lowercase form gives other bytes, so the vector pins the letter case")
    func theLowercaseFormDiffers() throws {
        for item in try Self.vector().cases where item.seedText != item.seedText.lowercased() {
            let families = EstateFingerprintFamilies(estateUUID: item.seedText.lowercased())
            let bytes = families.fingerprint(of: try Self.drawer(item)).toBytes()
            #expect(Self.hex(bytes) != item.fingerprintHex, "\(item.name)")
        }
    }
}
