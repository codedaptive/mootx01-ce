import Foundation
import Testing
@testable import mootx01

@Suite("shipped models manifest")
struct ShippedModelsManifestTests {
    struct Case: Sendable {
        let name: String
        let payload: String?
        let installed: String?
        let expected: PayloadFileOutcome<ShippedModelsManifest>
        let target: String?
    }

    @Test("models.json is placed from the release payload", arguments: [
        Case(name: "fresh install", payload: #"{"v":"1.2.0"}"#, installed: nil,
             expected: .placed, target: #"{"v":"1.2.0"}"#),
        Case(name: "upgrade replaces an older copy", payload: #"{"v":"1.2.0"}"#, installed: #"{"v":"1.1.0"}"#,
             expected: .placed, target: #"{"v":"1.2.0"}"#),
        Case(name: "same bytes", payload: #"{"v":"1.2.0"}"#, installed: #"{"v":"1.2.0"}"#,
             expected: .unchanged, target: #"{"v":"1.2.0"}"#),
        Case(name: "no payload carries it", payload: nil, installed: nil,
             expected: .missing, target: nil),
    ])
    func shippedModelsManifestIsPlacedFromThePayload(_ row: Case) throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("shipped-manifest-\(UUID().uuidString)", isDirectory: true)
        defer { try? fm.removeItem(at: root) }
        let models = root.appendingPathComponent("prefix/share/mootx01/models", isDirectory: true)
        let payloadModels = root.appendingPathComponent("payload/share/mootx01/models", isDirectory: true)
        let target = root.appendingPathComponent("prefix/share/mootx01/models.json")
        try fm.createDirectory(at: payloadModels, withIntermediateDirectories: true)
        if let text = row.payload {
            try Data(text.utf8).write(to: root.appendingPathComponent("payload/share/mootx01/models.json"))
        }
        if let text = row.installed {
            try fm.createDirectory(at: models, withIntermediateDirectories: true)
            try Data(text.utf8).write(to: target)
        }

        let outcome = ShippedModelsManifest.place(modelsDirectory: models, payloadDirectories: [payloadModels])
        #expect(outcome == row.expected, "\(row.name)")
        if let text = row.target {
            #expect(try Data(contentsOf: target) == Data(text.utf8), "\(row.name)")
        } else {
            #expect(!fm.fileExists(atPath: target.path), "\(row.name)")
        }
    }
}
