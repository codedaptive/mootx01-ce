import Foundation
import ModelRuntimeKitTestSupport
import Testing
@testable import ModelRuntimeKit

/// The classifier worker's wire contract, against the golden frames both
/// ports share (`ClassifierWireGolden`).
private typealias P = MootAIProtocol

private func decode<T: Decodable>(_ type: T.Type, _ json: String) throws -> T {
    try JSONDecoder().decode(type, from: Data(json.utf8))
}

/// The JSON object a value encodes to, for a key-for-key comparison.
private func object<T: Encodable>(_ value: T) throws -> NSDictionary {
    try #require(JSONSerialization.jsonObject(with: JSONEncoder().encode(value)) as? NSDictionary)
}

private func object(_ json: String) throws -> NSDictionary {
    try #require(JSONSerialization.jsonObject(with: Data(json.utf8)) as? NSDictionary)
}

/// A coded error a kit's classifier loader throws.
private struct CodedFailure: MootAIWireCoded, CustomStringConvertible {
    var wireCode: String { "needsSubdivision" }
    var description: String { "prompt too long" }
}

/// An error with no wire code.
private struct UncodedFailure: Error, CustomStringConvertible {
    var description: String { "disk is full" }
}

@Test("the classifier frames decode from the golden JSON both ports share and encode back to it")
func classifierFramesMatchTheGoldenJSON() throws {
    let load = try decode(P.Request.self, ClassifierWireGolden.load)
    #expect(load.protocolVersion == 6 && load.requestID == 7 && load.operationCount == 1)
    let sent = try #require(load.classifierLoad)
    #expect(sent.judgeTemplateSHA256 == "abc")
    #expect(sent.descriptor == (try decode(ModelPackageDescriptor.self, ClassifierWireGolden.descriptor)))
    #expect(try decode(P.Request.self, String(decoding: JSONEncoder().encode(load), as: UTF8.self)) == load)
    let judgeless = P.Request(protocolVersion: 6, requestID: 7, classifierLoad: .init(descriptor: sent.descriptor,
                                                                                      judgeTemplateSHA256: nil))
    #expect(try object(judgeless) == (try object(ClassifierWireGolden.loadWithoutJudge)))
    let shaped = P.Request(protocolVersion: 6, requestID: 3, shapedPrompt: .object(["prompt": .string("p"),
        "maximumInputTokens": .integer(6144), "maximumChunks": .integer(2), "maximumFacts": .integer(4),
        "deadlineUnixMilliseconds": .integer(1_790_000_000_000)]))
    #expect(try object(shaped) == (try object(ClassifierWireGolden.shaped)))

    let classify = try decode(P.Request.self, ClassifierWireGolden.classify)
    #expect(classify.classify == P.ClassifierRequest(packageID: "p", text: "Ada wrote",
        labels: [.init(id: "born", text: "born in")], multiLabel: true, taskRecipe: "kgf-finders-v2", limit: 1,
        deadlineUnixMilliseconds: 1_790_000_000_000))
    #expect(try object(classify) == (try object(ClassifierWireGolden.classify)))
    let unload = try decode(P.Request.self, ClassifierWireGolden.unload)
    #expect(unload.classifierUnload == P.ClassifierUnload(packageID: "p"))
    #expect(try object(unload) == (try object(ClassifierWireGolden.unload)))

    let classification = try decode(P.Response.self, ClassifierWireGolden.classification)
    #expect(classification.classification == P.ClassifierOutput(scores: [.init(labelID: "born", value: 0.8125)],
                                                               coveredLabels: 1, truncated: false))
    #expect(try object(classification) == (try object(ClassifierWireGolden.classification)))
    #expect(try object(P.Response.acknowledgement(requestID: 9, packageID: "p"))
            == (try object(ClassifierWireGolden.acknowledgement)))
    #expect(try object(P.Response.classifierFailure(requestID: 8, RuntimeFailure.reservedMarker))
            == (try object(ClassifierWireGolden.failure)))

    let generate = try decode(P.Request.self, ClassifierWireGolden.generate)
    #expect(generate.generate == P.GenerateRequest(packageID: "p", renderedInput: #"{"ids":[101,7]}"#,
        maximumOutputTokens: 512, deadlineUnixMilliseconds: 1_790_000_000_000))
    #expect(generate.operationCount == 1 && generate.isClassifierOperation)
    #expect(try object(generate) == (try object(ClassifierWireGolden.generate)))
    let generation = try decode(P.Response.self, ClassifierWireGolden.generation)
    #expect(generation.generation == P.GenerationOutput(text: #"{"scores":[0.5]}"#, stopReason: "token-scores",
                                                        inputTokens: 2, outputTokens: 2))
    #expect(try object(generation) == (try object(ClassifierWireGolden.generation)))
    var countless = P.Response(protocolVersion: 6, requestID: 10, result: nil, rawOutput: nil, error: nil)
    countless.generation = .init(text: "x", stopReason: "s", inputTokens: nil, outputTokens: nil)
    #expect(try object(countless) == (try object(ClassifierWireGolden.generationWithoutCounts)))
}

@Test("classifier failures cross the wire with their code, runtime failure, or text")
func aClassifierFailureCarriesItsWireCode() throws {
    #expect(try object(P.Response.classifierFailure(requestID: 4, CodedFailure())) == (try object(
        #"{"protocolVersion":6,"requestId":4,"error":"prompt too long","errorCode":"needsSubdivision"}"#)))
    #expect(try object(P.Response.classifierFailure(requestID: 4, UncodedFailure())) == (try object(
        #"{"protocolVersion":6,"requestId":4,"error":"disk is full"}"#)))
    #expect(try object(P.Response.classifierFailure(requestID: 4,
        ModelEngineRefusal(model: "m", reason: "no ANE resources"))) == (try object(
        #"{"protocolVersion":6,"requestId":4,"error":"m: the Neural Engine refused it: no ANE resources","runtimeFailure":"resourceDenied"}"#)))
    #expect(try object(P.Response.classifierFailure(requestID: 4, ModelComputeLadder.NoRung(
        reason: "neural-engine: compiled entry missing; not compiled at use; gpu: no gpu provider"))) == (try object(
        #"{"protocolVersion":6,"requestId":4,"error":"neural-engine: compiled entry missing; not compiled at use; gpu: no gpu provider","runtimeFailure":"unavailableBackend"}"#)))
}

@Test("every RuntimeFailure crosses the wire by its case name, and an unknown name is none")
func everyRuntimeFailureHasAWireName() {
    let all: [RuntimeFailure] = [.unsupportedPackage, .assetMismatch, .unavailableBackend, .resourceDenied, .cancelled,
                                 .deadlineExceeded, .inferenceFailed, .requestLimitExceeded, .malformedOutput, .reservedMarker]
    #expect(all.map(P.runtimeFailureName) == ["unsupportedPackage", "assetMismatch", "unavailableBackend", "resourceDenied",
        "cancelled", "deadlineExceeded", "inferenceFailed", "requestLimitExceeded", "malformedOutput", "reservedMarker"])
    for failure in all { #expect(P.runtimeFailure(named: P.runtimeFailureName(failure)) == failure) }
    #expect(P.runtimeFailure(named: "outOfMemory") == nil)
}

/// A deadline far past any test run (2100-01-01), in Unix milliseconds.
private let farDeadline: Int64 = 4_102_444_800_000

/// A backend that answers each label `value` and records its calls.
private actor ScriptedClassifier: ModelRuntimeBackend {
    let value: Double
    let failure: RuntimeFailure?
    private(set) var unloaded = false
    init(value: Double, failure: RuntimeFailure? = nil) { self.value = value; self.failure = failure }
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        if let failure { throw failure }
        return RuntimeClassification(requestID: request.requestID,
            scores: request.labels.map { RuntimeScore(labelID: $0.id, value: value) },
            coveredLabels: request.labels.count, truncated: false)
    }
    /// Echoes the rendered input back as its output, or answers `output` bytes when set.
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        if let failure { throw failure }
        return RuntimeGeneration(bytes: output ?? request.renderedInput, stopReason: "token-scores",
                                 inputTokens: 3, outputTokens: nil)
    }
    var output: Data?
    func answer(_ bytes: Data) { output = bytes }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample { .init(residentBytes: nil, workerBytes: nil, sampledAt: now) }
    func unload() async { unloaded = true }
}

private actor LoadLog {
    private(set) var all: [String] = []
    func add(_ packageID: String, _ template: String?) { all.append(packageID + ":" + (template ?? "-")) }
}

private func descriptor(_ name: String) throws -> ModelPackageDescriptor {
    let golden = try decode(ModelPackageDescriptor.self, ClassifierWireGolden.descriptor)
    return try ModelPackageDescriptor(packageID: "", checkpointRevision: name, assets: golden.assets,
        tokenizerHash: golden.tokenizerHash, architecture: golden.architecture, precision: golden.precision,
        backendABI: golden.backendABI, adapterVersion: golden.adapterVersion, supportedTaskKinds: golden.supportedTaskKinds,
        languages: golden.languages, inputLimit: golden.inputLimit, outputLimit: golden.outputLimit,
        installedBytes: golden.installedBytes, estimatedPeakBytes: golden.estimatedPeakBytes).identified()
}

@Test("the classifier loop serves a generation with the backend's own output as text, and refuses output that is not UTF-8")
func classifierLoopServesGenerations() async throws {
    let backend = ScriptedClassifier(value: 0)
    var backends: [String: any ModelRuntimeBackend] = ["lingua": backend]
    let load: CoreAIClassifierWorkerLoop.Load = { _, _ in backend }
    func generate(_ id: UInt64, _ packageID: String) -> P.Request {
        .init(protocolVersion: P.version, requestID: id, generate: .init(packageID: packageID, renderedInput: #"{"ids":[1]}"#,
            maximumOutputTokens: 4, deadlineUnixMilliseconds: farDeadline))
    }
    let answered = await CoreAIClassifierWorkerLoop.answer(generate(1, "lingua"), backends: &backends, load: load)
    #expect(answered.generation == P.GenerationOutput(text: #"{"ids":[1]}"#, stopReason: "token-scores",
                                                      inputTokens: 3, outputTokens: nil))
    #expect(await CoreAIClassifierWorkerLoop.answer(generate(2, "absent"), backends: &backends, load: load).runtimeFailure
            == "unsupportedPackage")
    await backend.answer(Data([0xff, 0xfe]))
    let refused = await CoreAIClassifierWorkerLoop.answer(generate(3, "lingua"), backends: &backends, load: load)
    #expect(refused.runtimeFailure == "malformedOutput" && refused.generation == nil)
}

@Test("the classifier loop loads, classifies with the backend's own output, refuses an unknown package by name, passes a backend's runtime failure by name, and unloads")
func classifierLoopServesItsOperations() async throws {
    let good = ScriptedClassifier(value: 0.8125)
    let refusing = ScriptedClassifier(value: 0, failure: .reservedMarker)
    let loads = LoadLog()
    let goodID = try descriptor("good").packageID
    let refusingID = try descriptor("refusing").packageID
    let load: CoreAIClassifierWorkerLoop.Load = { descriptor, template in
        await loads.add(descriptor.packageID, template)
        return descriptor.packageID == goodID ? good : refusing
    }
    var backends: [String: any ModelRuntimeBackend] = [:]
    func ask(_ request: P.Request) async -> P.Response {
        await CoreAIClassifierWorkerLoop.answer(request, backends: &backends, load: load)
    }
    func classify(_ id: UInt64, _ packageID: String) -> P.Request {
        .init(protocolVersion: P.version, requestID: id, classify: .init(packageID: packageID, text: "Ada wrote",
            labels: [.init(id: "a", text: "A"), .init(id: "b", text: "B")], multiLabel: true, taskRecipe: "r", limit: 2,
            deadlineUnixMilliseconds: farDeadline))
    }
    let shaped = MootAIPayload.object(["prompt": .string("p"), "maximumInputTokens": .integer(1),
                                       "maximumChunks": .integer(1), "maximumFacts": .integer(1)])
    #expect(await ask(classify(1, goodID)).runtimeFailure == "unsupportedPackage")
    #expect(await ask(.init(protocolVersion: P.version, requestID: 2,
        classifierLoad: .init(descriptor: try descriptor("good"), judgeTemplateSHA256: "lib")))
        == P.Response.acknowledgement(requestID: 2, packageID: goodID))
    #expect(await ask(.init(protocolVersion: P.version, requestID: 3,
        classifierLoad: .init(descriptor: try descriptor("good"), judgeTemplateSHA256: "lib"))).acknowledgedPackageID == goodID)
    #expect(await loads.all == ["\(goodID):lib"])
    let answered = await ask(classify(4, goodID))
    #expect(answered.error == nil && answered.requestID == 4)
    #expect(answered.classification == P.ClassifierOutput(scores: [.init(labelID: "a", value: 0.8125), .init(labelID: "b", value: 0.8125)],
                                                         coveredLabels: 2, truncated: false))
    _ = await ask(.init(protocolVersion: P.version, requestID: 5,
        classifierLoad: .init(descriptor: try descriptor("refusing"), judgeTemplateSHA256: nil)))
    let refused = await ask(classify(6, refusingID))
    #expect(refused.runtimeFailure == "reservedMarker" && refused.classification == nil && refused.error != nil)
    #expect(await ask(.init(protocolVersion: P.version, requestID: 7, classifierUnload: .init(packageID: goodID)))
            == P.Response.acknowledgement(requestID: 7, packageID: goodID))
    #expect(await good.unloaded)
    #expect(await ask(classify(8, goodID)).runtimeFailure == "unsupportedPackage")
    // Another worker's operation, two operations, or another protocol version are refused.
    #expect(await ask(.init(protocolVersion: P.version, requestID: 9, shapedPrompt: shaped)).error
        == "the classifier worker serves no extraction or shaped prompt")
    #expect(await ask(.init(protocolVersion: P.version, requestID: 10, shapedPrompt: shaped,
        classifierUnload: .init(packageID: "x"))).error
        == "classifier worker request must select exactly one operation")
    #expect(await ask(.init(protocolVersion: 3, requestID: 11, classifierUnload: .init(packageID: "x"))).error
        == "unsupported classifier worker protocol 3")
}

@Test("the classifier worker checks identity before loading or acknowledging", arguments: ["underived", "zeroLimit", "loaded"])
func theClassifierWorkerRefusesAnInvalidIdentityBeforeAcknowledging(_ row: String) async throws {
    let golden = try decode(ModelPackageDescriptor.self, ClassifierWireGolden.descriptor)
    let invalidLimit = ModelPackageDescriptor(packageID: "", checkpointRevision: golden.checkpointRevision,
        assets: golden.assets, tokenizerHash: golden.tokenizerHash, architecture: golden.architecture,
        precision: golden.precision, backendABI: golden.backendABI, adapterVersion: golden.adapterVersion,
        supportedTaskKinds: golden.supportedTaskKinds, languages: golden.languages, inputLimit: 0,
        outputLimit: golden.outputLimit, installedBytes: golden.installedBytes, estimatedPeakBytes: golden.estimatedPeakBytes)
    let package = row == "zeroLimit" ? try invalidLimit.identified() : golden
    let backend = ScriptedClassifier(value: 0)
    let loads = LoadLog()
    var backends: [String: any ModelRuntimeBackend] = row == "loaded" ? [package.packageID: backend] : [:]
    let request = P.Request(protocolVersion: P.version, requestID: 42,
        classifierLoad: .init(descriptor: package, judgeTemplateSHA256: nil))
    let response = await CoreAIClassifierWorkerLoop.answer(request, backends: &backends) { descriptor, template in
        await loads.add(descriptor.packageID, template)
        return backend
    }
    #expect(response.runtimeFailure == "unsupportedPackage")
    #expect(response == P.Response.classifierFailure(requestID: 42, RuntimeFailure.unsupportedPackage))
    if row == "loaded" {
        #expect((backends[package.packageID] as? ScriptedClassifier) === backend)
    } else {
        #expect(backends[package.packageID] == nil)
    }
    #expect(await loads.all.isEmpty)
}

/// The shared fixture's model operations (`Conformance/worker_protocol_v6.json`,
/// `classifierRefusals`), each refused by the classifier worker in its own words.
@Test("a request selecting a model operation counts it, and the classifier worker refuses it")
func theClassifierWorkerRefusesModelOperations() async throws {
    let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .appendingPathComponent("Conformance/worker_protocol_v6.json")
    let fixture = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
    let refusals = try #require(fixture["classifierRefusals"] as? [[String: Any]])
    #expect(!refusals.isEmpty)
    for row in refusals {
        let request = try JSONDecoder().decode(
            P.Request.self, from: JSONSerialization.data(withJSONObject: try #require(row["frame"])))
        #expect(request.operationCount == 1 && request.isModelOperation && !request.isClassifierOperation)
        var backends: [String: any ModelRuntimeBackend] = [:]
        let response = await CoreAIClassifierWorkerLoop.answer(request, backends: &backends) { _, _ in
            throw RuntimeFailure.unsupportedPackage
        }
        #expect(response.error == row["error"] as? String && response.requestID == request.requestID)
    }
}
