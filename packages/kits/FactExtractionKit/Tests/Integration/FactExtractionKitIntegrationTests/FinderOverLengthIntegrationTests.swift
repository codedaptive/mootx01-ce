#if os(macOS) && canImport(CoreAI)
import CoreAI
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing

@Suite struct FinderOverLengthIntegrationTests {
    private static let packageKey = "MOOT_KGF_FINDERS_PACKAGE"
    private static var package: URL? {
        guard let path = ProcessInfo.processInfo.environment[packageKey], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    @Test(.enabled(if: Self.package != nil, "set MOOT_KGF_FINDERS_PACKAGE to an export's router/coreai/"))
    func arcticSpanOverLargestLengthNeedsSubdivision() async throws {
        let package = try FactFinderPackage(directory: try #require(Self.package), runtime: "gliclass-coreai")
        let index = try #require(package.members.firstIndex { $0.variant.kind == .arctic })
        let member = package.members[index]
        let memberDirectory = member.seed.directory
        let manifest = try #require(member.seed.arctic)
        let largest = try #require(manifest.sequenceLengths.max())
        let descriptor = try arcticMemberDescriptor(memberDirectory)
        try descriptor.validateIdentity()
        let file = try ArcticMemberTokenizer.File.present(in: memberDirectory)
        let vocabID = try #require(descriptor.assets.first { $0.name == file.name }).sha256
        let tokenizer = try ArcticMemberTokenizer(directory: memberDirectory, file: file, vocabID: vocabID)
        var words = largest, span = "", tokens = 0
        while tokens <= largest, words <= largest * 4 {
            span = Array(repeating: "age", count: words).joined(separator: " ")
            tokens = try tokenizer.tokenize(span).count
            words += 64
        }
        try #require(tokens > largest)
        print("finders-over-length span tokens \(tokens) largest_L \(largest)")
        let backend = try await CoreAIArcticSelectorFactory(directory: memberDirectory).load(descriptor: descriptor)
        let finders = try RuntimeFactFinders(package: package) { _, _, request in try await backend.classify(request) }
        var thrown: (any Error)?
        do { _ = try await finders.findPass(index, spans: [span]) } catch { thrown = error }
        await backend.unload()
        let expected = FactExtractionError.needsSubdivision("finder member input exceeds its largest sequence length")
        let result = thrown as? FactExtractionError == expected ? "needsSubdivision" : thrown.map { "\($0)" } ?? "no error"
        print("finders-over-length member \(member.seed.name) tokens \(tokens) largest_L \(largest) result \(result)")
        #expect(thrown as? FactExtractionError == expected)
    }
}
#endif
