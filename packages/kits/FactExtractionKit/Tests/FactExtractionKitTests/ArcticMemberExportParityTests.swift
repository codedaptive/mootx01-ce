#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

enum ArcticExportParity {
    static let environmentKey = "MOOT_ARCTIC_FINDER_MEMBER"
    static let bound = 0.01

    static var member: URL? {
        guard let path = ProcessInfo.processInfo.environment[environmentKey], !path.isEmpty else { return nil }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    struct Member {
        let reference: ArcticLengthsReference
        let manifest: ArcticMemberManifest
        let tokenizer: ArcticMemberTokenizer
        let backend: any ModelRuntimeBackend

        func routed(_ length: ArcticLengthsReference.Length) throws -> [(span: ArcticLengthsReference.Length.Span, ids: [Int32])] {
            try length.spans.map { (span: $0, ids: try tokenizer.tokenize($0.text)) }
                .filter { ArcticGraphForm.graphLength(tokens: $0.ids.count, lengths: manifest.sequenceLengths) == length.length }
        }

        func gaps(_ span: ArcticLengthsReference.Length.Span, name: String) async throws -> [(label: String, difference: Double, line: String)] {
            let request = ClassificationRequest(requestID: UUID(), text: span.text, labels: manifest.routingLabels, multiLabel: true,
                taskRecipe: FactFinderPackage.architectureName, limit: manifest.labels.count, deadline: Date().addingTimeInterval(60))
            let scores = Dictionary(uniqueKeysWithValues: try await backend.classify(request).scores.map { ($0.labelID, $0.value) })
            return try zip(manifest.labels, span.probabilities).map { label, expected in
                let observed = try #require(scores["categories/" + label])
                let difference = abs(observed - expected)
                #expect(difference.isFinite, "\(name)/\(label): product \(observed), lab \(expected)")
                return (label, difference, "\(name)/\(label): product \(observed), lab \(expected)")
            }
        }
    }

    static func load() async throws -> Member {
        let directory = try #require(member)
        let reference = try ArcticLengthsReference(contentsOf: directory)
        let manifest = try ArcticMemberManifest(directory: directory)
        #expect(reference.labels == manifest.labels)
        #expect(reference.temperature == manifest.temperature)
        #expect(reference.lengths.map(\.length) == manifest.sequenceLengths)
        let descriptor = try FinderEngineLive.descriptor(directory, member: .arctic)
        try descriptor.validateIdentity()
        try descriptor.validateAssets()
        let file = try ArcticMemberTokenizer.File.present(in: directory)
        let tokenizer = try ArcticMemberTokenizer(directory: directory, file: file,
            vocabID: try #require(descriptor.assets.first { $0.name == file.name }?.sha256))
        let backend = try await CoreAIArcticSelectorFactory(directory: directory).load(descriptor: descriptor)
        return Member(reference: reference, manifest: manifest, tokenizer: tokenizer, backend: backend)
    }
}

@Test("an exported arctic-finder-member-coreai member reproduces the lab reference within 0.01 at every length",
      .enabled(if: ArcticExportParity.member != nil, "set MOOT_ARCTIC_FINDER_MEMBER to an Arctic member of the export's coreai/"))
func exportedArcticFinderMemberMatchesReferenceAtEveryLength() async throws {
    let member = try await ArcticExportParity.load()
    for length in member.reference.lengths {
        let routed = try member.routed(length)
        #expect(!routed.isEmpty, "length \(length.length) has no span that routes to it")
        var worst = (difference: 0.0, span: "", label: "")
        var idMismatches: [String] = [], overTolerance: [String] = []
        for (span, ids) in routed {
            let name = "\(span.rowID)#\(span.spanIndex)"
            var labIDs = span.inputIDs
            while labIDs.last == member.tokenizer.padTokenID { labIDs.removeLast() }
            if ids != labIDs {
                let first = Array(zip(ids, labIDs)).firstIndex { $0 != $1 } ?? min(ids.count, labIDs.count)
                idMismatches.append("\(name): product \(ids.count) ids, lab \(labIDs.count), first difference at \(first)")
            }
            for gap in try await member.gaps(span, name: name) {
                if gap.difference > worst.difference { worst = (gap.difference, name, gap.label) }
                if gap.difference > ArcticExportParity.bound { overTolerance.append(gap.line) }
            }
        }
        print("arctic-parity coreai length=\(length.length) spans=\(routed.count) skipped=\(length.spans.count - routed.count) labels=\(member.manifest.labels.count) max_abs_diff=\(worst.difference) worst_span=\(worst.span) worst_label=\(worst.label) id_mismatches=\(idMismatches.count) over_tolerance=\(overTolerance.count)")
        for line in overTolerance { print("arctic-parity coreai over_tolerance \(line)") }
        #expect(idMismatches.isEmpty, "\(idMismatches)")
        #expect(overTolerance.isEmpty, "\(overTolerance)")
    }
    await member.backend.unload()
}

@Test("an exported Arctic member reproduces the lab within 0.01 at both graph boundaries of every length",
      .enabled(if: ArcticExportParity.member != nil, "set MOOT_ARCTIC_FINDER_MEMBER to an Arctic member of the export's coreai/"))
func exportedArcticFinderMemberMatchesReferenceAtGraphBoundaries() async throws {
    let member = try await ArcticExportParity.load()
    let lengths = member.manifest.sequenceLengths
    for length in member.reference.lengths {
        let routed = try member.routed(length)
        let shortest = try #require(routed.min { $0.ids.count < $1.ids.count }, "length \(length.length) has no span that routes to it")
        let longest = try #require(routed.max { $0.ids.count < $1.ids.count }, "length \(length.length) has no span that routes to it")
        #expect(longest.ids.count == length.length, "longest span at length \(length.length) must fill the graph")
        for (name, boundary) in [("shortest", shortest), ("longest", longest)] {
            let count = boundary.ids.count
            #expect(ArcticGraphForm.graphLength(tokens: count, lengths: lengths) == length.length, "\(name) boundary")
            #expect(boundary.span.probabilities.count == member.manifest.labels.count, "\(name) boundary probability count")
            let gaps = try await member.gaps(boundary.span, name: name)
            let over = gaps.filter { $0.difference > ArcticExportParity.bound }.map(\.line)
            print("arctic-boundary coreai length=\(length.length) \(name) content_tokens=\(count - 2) scored_labels=\(gaps.count) max_abs_diff=\(gaps.map(\.difference).max() ?? 0) over_tolerance=\(over.count)")
            for line in over { print("arctic-boundary coreai over_tolerance \(line)") }
            #expect(over.isEmpty, "\(over)")
        }
    }
    await member.backend.unload()
}
#endif
