#if os(macOS) && canImport(CoreAI)
import CoreAI
import CorpusKitProviders
import Darwin
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Testing

@Suite struct ArcticFP16LiveIntegrationTests {
    @Test(.enabled(if: ProcessInfo.processInfo.environment["MOOT_ARCTIC_FP16_MEMBER"]?.isEmpty == false,
                   "set MOOT_ARCTIC_FP16_MEMBER to the member folder"))
    func fp16MemberMatchesReferenceAtEveryLength() async throws {
        let folder = URL(fileURLWithPath: try #require(ProcessInfo.processInfo.environment["MOOT_ARCTIC_FP16_MEMBER"]),
                         isDirectory: true)
        let member = folder.lastPathComponent
        try reportReceipt(folder: folder)
        let manifest = try ArcticMemberManifest(directory: folder)
        let reference = try ArcticLengthsReference(contentsOf: folder)
        try #require(reference.labels == manifest.labels)
        let file = try ArcticMemberTokenizer.File.present(in: folder)
        let tokenizer = try ArcticMemberTokenizer(directory: folder, file: file, vocabID: "arctic-fp16-live")
        let padTokenID = tokenizer.padTokenID
        let placements = ModelPlacements()
        let name = "arctic finder member \(member)"
        let descriptor = try arcticMemberDescriptor(folder)
        let compiles = await ModelCompileAhead.compile(
            descriptor,
            loaders: ModelHostLoaders(backendRegistrations: [FactExtractionHostRegistration.registration]),
            units: [.neuralEngine], announce: { _, _ in })
        for compile in compiles {
            print("Arctic FP16 live \(member) compile_ahead \(compile.unit.rawValue): \(compile.outcome)")
        }
        let (model, functions) = try await CoreAIModelLoad.model(
            contentsOf: folder.appendingPathComponent("selector.aimodel"), preferring: .neuralEngine, name: name,
            recordingIn: placements
        ) { model in
            (model, try ArcticGraphForm.finderMember.functions(lengths: manifest.sequenceLengths,
                                                               load: { try model.loadFunction(named: $0) }))
        }
        let placement = try #require(placements.all().first { $0.model == name })
        #expect(placement.unit == .neuralEngine)
        let fallback = placement.fallbackReason.map { " fallback_reason \($0)" } ?? ""
        let graphs = try ArcticGraphForm.finderMember.graphs(
            functions, headOrder: ["categories"], tokenizer: file,
            outputs: { Array($0.descriptor.outputNames) }, inputs: { CoreAIFunctionDescriber.inputs(of: $0) })
        for length in manifest.sequenceLengths {
            let entry = try #require(graphs[length])
            let lengthReference = try #require(reference.lengths.first { $0.length == length })
            let spans = lengthReference.spans.prefix(64)
            try #require(!spans.isEmpty)
            var maximum = 0.0
            var over: [String] = []
            for span in spans {
                try #require(span.probabilities.count == manifest.labels.count)
                var tokens = span.inputIDs
                while tokens.last == padTokenID { tokens.removeLast() }
                let inputs = try entry.ids.inputs(tokens: tokens, padTokenID: padTokenID, length: length)
                await CoreAIExecutionGate.shared.acquire()
                defer { CoreAIExecutionGate.shared.release() }
                var outputs = try await entry.graph.run(inputs: inputs)
                let removed = outputs.remove("categories")?.ndArray
                let array = try #require(removed)
                let logits = try ArcticGraphForm.finderMember.logits(array, count: manifest.labels.count)
                for (label, (logit, expected)) in zip(manifest.labels, zip(logits, span.probabilities)) {
                    let probability = 1 / (1 + exp(-Double(logit) / manifest.temperature))
                    let difference = abs(probability - expected)
                    #expect(difference.isFinite)
                    maximum = max(maximum, difference)
                    if difference > 0.01 { over.append("\(span.rowID)#\(span.spanIndex)/\(label): product \(probability), lab \(expected)") }
                }
            }
            let peak = try Self.peakFootprint()
            print("Arctic FP16 live \(member) main_l\(length): loaded_on \(placement.unit.rawValue) measured_peak_bytes \(peak) max_abs_dp \(String(format: "%.6f", maximum)) spans \(spans.count) over_tolerance \(over.count)\(fallback)")
            for line in over { print("Arctic FP16 live \(member) main_l\(length) over_tolerance \(line)") }
            #expect(over.isEmpty, "\(over)")
        }
        let largest = try #require(manifest.sequenceLengths.last)
        var counts: [Int] = []
        for conformance in try ArcticSpanSplitConformanceTests.vector().cases {
            let scalars = Array(conformance.text.unicodeScalars)
            for span in conformance.spans ?? [] {
                do {
                    counts.append(try tokenizer.tokenize(String(String.UnicodeScalarView(scalars[span[0]..<span[1]]))).count)
                } catch RuntimeFailure.reservedMarker {
                    continue
                }
            }
        }
        print("Arctic FP16 live \(member) overflow: spans \(counts.count) over_largest_L \(counts.filter { $0 > largest }.count) largest_L \(largest) max_t \(counts.max() ?? 0)")
    }

    @Test func referenceDecodesTheShippedLengthsForm() throws {
        let json = """
        {"labels":["alpha","beta"],"temperature":1.5,
         "lengths":[{"length":512,"spans":[{"row_id":"row-7","span_index":2,"text":"sample",
           "input_ids":[101,42,102,0],"probabilities":[0.25,0.75],"probabilities_fp32":[0.24,0.76]}]}],
         "fp16_vs_fp32":{"max_abs_dp":0.01}}
        """
        let reference = try JSONDecoder().decode(ArcticLengthsReference.self, from: Data(json.utf8))
        #expect(reference.labels == ["alpha", "beta"])
        #expect(reference.temperature == 1.5)
        let length = try #require(reference.lengths.first)
        #expect(length.length == 512)
        let span = try #require(length.spans.first)
        #expect(span.rowID == "row-7")
        #expect(span.inputIDs == [101, 42, 102, 0])
        #expect(span.probabilities == [0.25, 0.75])
    }

    private func reportReceipt(folder: URL) throws {
        let member = folder.lastPathComponent
        let packageURL = folder.appendingPathComponent("package_receipt.json")
        let package = try FileManager.default.fileExists(atPath: packageURL.path)
            ? JSONSerialization.jsonObject(with: Data(contentsOf: packageURL)) as? [String: Any] : nil
        let parity = package?["parity"] as? [String: Any]
        let vsLab = (parity?["vs_lab"] as? [String: Any])?["max_abs"].map { "\($0)" } ?? "absent"
        guard FileManager.default.fileExists(atPath: ModelPackageReceipt.url(in: folder).path) else {
            print("Arctic FP16 live \(member) receipt: no \(ModelPackageReceipt.fileName) vs_lab \(vsLab)")
            return
        }
        let receipt = try ModelPackageReceipt(in: folder)
        let raw = try JSONSerialization.jsonObject(with: Data(contentsOf: ModelPackageReceipt.url(in: folder)))
        let reference = (raw as? [String: Any])?["reference_max_abs_probability"].map { "\($0)" } ?? "absent"
        print("Arctic FP16 live \(member) receipt: measured_peak_bytes \(receipt.measuredPeakBytes) "
              + "reference_max_abs_probability \(reference) vs_lab \(vsLab)")
    }

    private static func peakFootprint() throws -> Int64 {
        var info = task_vm_info_data_t()
        var count = mach_msg_type_number_t(MemoryLayout<task_vm_info_data_t>.size / MemoryLayout<integer_t>.size)
        let status = withUnsafeMutablePointer(to: &info) { pointer in
            pointer.withMemoryRebound(to: integer_t.self, capacity: Int(count)) {
                task_info(mach_task_self_, task_flavor_t(TASK_VM_INFO), $0, &count)
            }
        }
        try #require(status == KERN_SUCCESS)
        return info.ledger_phys_footprint_peak
    }
}
#endif
