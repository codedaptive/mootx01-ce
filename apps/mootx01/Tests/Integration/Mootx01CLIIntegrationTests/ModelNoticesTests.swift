import Foundation
import Testing
@testable import mootx01

@Suite("model notices", .quietOutput)
struct ModelNoticesTests {
    struct Case: Sendable {
        let name: String
        let payload: String?
        let installed: String?
        /// The models directory listed first in the payload directories,
        /// before the release payload.
        let ownDirectoryFirst: Bool
        let expected: PayloadFileOutcome<ModelNotices>
        let target: String?
    }

    @Test("place notices from the release payload", arguments: [
        Case(name: "fresh install", payload: "release notices\n", installed: nil,
             ownDirectoryFirst: false, expected: .placed, target: "release notices\n"),
        Case(name: "replace older notices", payload: "release notices\n", installed: "old notices\n",
             ownDirectoryFirst: false, expected: .placed, target: "release notices\n"),
        Case(name: "same bytes", payload: "release notices\n", installed: "release notices\n",
             ownDirectoryFirst: false, expected: .unchanged, target: "release notices\n"),
        Case(name: "no payload or installed notices", payload: nil, installed: nil,
             ownDirectoryFirst: false, expected: .missing, target: nil),
        Case(name: "no payload but installed notices", payload: nil, installed: "installed notices\n",
             ownDirectoryFirst: false, expected: .unchanged, target: "installed notices\n"),
        Case(name: "own directory skipped", payload: "release notices\n", installed: "old notices\n",
             ownDirectoryFirst: true, expected: .placed, target: "release notices\n"),
    ])
    func place(_ row: Case) throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("model-notices-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let models = root.appendingPathComponent("prefix/share/mootx01/models", isDirectory: true)
        let payload = root.appendingPathComponent("payload/share/mootx01/models", isDirectory: true)
        let target = models.appendingPathComponent("THIRD_PARTY_MODEL_NOTICES.txt")
        try fm.createDirectory(at: payload, withIntermediateDirectories: true)
        if let text = row.payload {
            try Data(text.utf8).write(to: payload.appendingPathComponent("THIRD_PARTY_MODEL_NOTICES.txt"))
        }
        if let text = row.installed {
            try fm.createDirectory(at: models, withIntermediateDirectories: true)
            try Data(text.utf8).write(to: target)
        }

        let outcome = ModelNotices.place(modelsDirectory: models, payloadDirectories: row.ownDirectoryFirst ? [models, payload] : [payload])
        #expect(outcome == row.expected, "\(row.name)")
        if let text = row.target {
            #expect(try Data(contentsOf: target) == Data(text.utf8), "\(row.name)")
        } else {
            #expect(!fm.fileExists(atPath: target.path), "\(row.name)")
            #expect(!fm.fileExists(atPath: models.path), "\(row.name)")
        }
    }

    @Test func symlinkedBinaryFindsPayloadBesideRealBinary() throws {
        let fm = FileManager.default
        let root = fm.temporaryDirectory.appendingPathComponent("model-notices-\(UUID().uuidString)", isDirectory: true)
        try fm.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? fm.removeItem(at: root) }
        let realBinary = root.appendingPathComponent("real/bin/mootx01")
        let link = root.appendingPathComponent("link/bin/mootx01")
        let payload = root.appendingPathComponent("real/bin/share/mootx01/models", isDirectory: true)
        let models = root.appendingPathComponent("prefix/share/mootx01/models", isDirectory: true)
        try fm.createDirectory(at: payload, withIntermediateDirectories: true)
        try fm.createDirectory(at: link.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("binary".utf8).write(to: realBinary)
        try Data("release notices\n".utf8).write(to: payload.appendingPathComponent("THIRD_PARTY_MODEL_NOTICES.txt"))
        try fm.createSymbolicLink(at: link, withDestinationURL: realBinary)

        let outcome = ModelNotices.place(modelsDirectory: models,
            payloadDirectories: RequiredModels.payloadModelsDirectories(besideBinary: link))
        try #require(outcome == .placed)
        #expect(try Data(contentsOf: models.appendingPathComponent("THIRD_PARTY_MODEL_NOTICES.txt")) == Data("release notices\n".utf8))
    }
}
