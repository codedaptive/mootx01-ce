import Foundation
import Testing
@testable import ModelRuntimeKit

struct MootAIHostingArgumentsRow: Sendable, CustomTestStringConvertible {
    let hosting: MootAIHosting
    let gpuFirst: Set<String>
    let startUnit: ModelComputeUnit?
    let expected: [String]
    var testDescription: String { expected.joined(separator: " ") }
}

@Suite("MootAIHosting")
struct MootAIHostingTests {

@Test("the hosting's start arguments: the encoders, the GPU-first models in order, the start unit, then the worker options after --",
      arguments: [
    MootAIHostingArgumentsRow(
        hosting: MootAIHosting(spanEncoder: URL(fileURLWithPath: "/e"), pairScorer: URL(fileURLWithPath: "/s"),
                               workerArguments: ["--asset", "/a.aimodel"]),
        gpuFirst: ["nuextract", "arctic"], startUnit: nil,
        expected: ["--span-encoder", "/e", "--pair-scorer", "/s", "--gpu-first", "arctic", "--gpu-first", "nuextract",
                   "--", "--asset", "/a.aimodel"]),
    MootAIHostingArgumentsRow(
        hosting: MootAIHosting(spanEncoder: URL(fileURLWithPath: "/e"), workerArguments: ["x"]),
        gpuFirst: ["b", "a"], startUnit: .cpu,
        expected: ["--span-encoder", "/e", "--gpu-first", "a", "--gpu-first", "b", "--start-unit", "cpu", "--", "x"]),
    MootAIHostingArgumentsRow(hosting: MootAIHosting(), gpuFirst: [], startUnit: nil, expected: []),
])
func theHostingsStartArgumentsEndWithTheWorkerOptions(_ row: MootAIHostingArgumentsRow) {
    #expect(row.hosting.arguments(gpuFirst: row.gpuFirst, startUnit: row.startUnit) == row.expected)
}

@Test("a hosting is empty only when it hosts nothing")
func aHostingIsEmptyOnlyWhenItHostsNothing() {
    #expect(!MootAIHosting(workerArguments: []).isEmpty)
    #expect(MootAIHosting().isEmpty)
}
}
