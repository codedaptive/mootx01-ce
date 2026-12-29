#if os(macOS) && canImport(CoreAI) && canImport(MootAIProgram)
import Darwin
import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit
@testable import MootAIProgram

@Suite("mootai refused classifier load", .serialized)
struct MootAIRefusedLoadServeTests {
    @Test("a refused classifier load is answered and serving continues")
    func aRefusedClassifierLoadIsAnsweredAndServingContinues() async throws {
        let toLoop = try testPipe()
        let fromLoop = try testPipe()
        defer {
            try? toLoop.fileHandleForReading.close()
            try? toLoop.fileHandleForWriting.close()
            try? fromLoop.fileHandleForReading.close()
            try? fromLoop.fileHandleForWriting.close()
        }
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, _ in
            (RefusedLoadServingBackend(), HostedPlacement(unit: .neuralEngine))
        }))
        let valid = try servingDescriptor()
        let refused = servingDescriptor(packageID: "refused", task: "cl\u{00E4}ssification")
        // Drain while serve runs: decorated answers can fill the pipe and block
        // the very write that must finish before serve can return.
        let reader = readAnswers(from: fromLoop.fileHandleForReading)
        let serving = Task {
            try await MootAICommand.serve(host: host, input: toLoop.fileHandleForReading,
                                          output: fromLoop.fileHandleForWriting)
        }
        try MootAIProtocol.write(MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: 1,
            classifierLoad: .init(descriptor: refused, judgeTemplateSHA256: nil)), to: toLoop.fileHandleForWriting)
        try MootAIProtocol.write(MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: 2,
            health: .init()), to: toLoop.fileHandleForWriting)
        try MootAIProtocol.write(MootAIProtocol.Request(protocolVersion: MootAIProtocol.version, requestID: 3,
            classifierLoad: .init(descriptor: valid, judgeTemplateSHA256: nil)), to: toLoop.fileHandleForWriting)
        try toLoop.fileHandleForWriting.close()
        guard let (served, answers) = try await finish(serving, output: fromLoop.fileHandleForWriting,
                                                       reader: reader) else {
            // The defer closes all four ends, so a write blocked on fromLoop fails with EPIPE.
            // Leave a stuck serve task running: joining it would defeat the deadline.
            Issue.record("Serve or response drain did not finish within 5 s; closing both pipes")
            return
        }
        if case .failure(let error) = served { Issue.record("Serving threw: \(error)") }
        #expect(answers[1]?.runtimeFailure == "unsupportedPackage")
        #expect(answers[1]?.error == "unsupportedPackage")
        #expect(answers[1] != nil && answers[1]?.errorCode == nil)
        #expect(answers[2] != nil && answers[2]?.error == nil)
        #expect(answers[3]?.acknowledgedPackageID == valid.packageID && answers[3]?.error == nil)
    }
}

private func testPipe() throws -> Pipe {
    // A sibling spawn between Pipe() and fcntl can still inherit an end;
    // in-process tests accept that window because these calls aren't atomic.
    let pipe = Pipe()
    for end in [pipe.fileHandleForReading, pipe.fileHandleForWriting] {
        try #require(fcntl(end.fileDescriptor, F_SETFD, FD_CLOEXEC) == 0)
    }
    // Closing a reader on timeout must not send SIGPIPE to the test process.
    try #require(fcntl(pipe.fileHandleForWriting.fileDescriptor, F_SETNOSIGPIPE, 1) == 0)
    return pipe
}

private typealias Answers = [UInt64: MootAIProtocol.Response]

private func readAnswers(from input: FileHandle) -> AsyncThrowingStream<Answers, any Error> {
    // The stream buffers one completed map even if EOF precedes the await.
    // Blocking read(2) belongs on its own thread, off the cooperative pool.
    AsyncThrowingStream { continuation in
        Thread.detachNewThread {
            do {
                var answers: Answers = [:]
                while let answer = try MootAIProtocol.read(MootAIProtocol.Response.self,
                                                           from: input, allowCleanEOF: true) {
                    answers[answer.requestID] = answer
                }
                continuation.yield(answers)
                continuation.finish()
            } catch {
                continuation.finish(throwing: error)
            }
        }
    }
}

private typealias Outcome = (Result<Void, any Error>, Answers)

private func finish(_ serving: Task<Void, any Error>, output: FileHandle,
                    reader: AsyncThrowingStream<Answers, any Error>) async throws -> Outcome? {
    // A task group would join the loser even after cancellation: Task.value
    // ignores it. Only the first finisher gets to resume the test.
    try await withCheckedThrowingContinuation { continuation in
        let pending = Mutex<CheckedContinuation<Outcome?, any Error>?>(continuation)
        @Sendable func resolve(_ result: Result<Outcome?, any Error>) {
            pending.withLock { slot in
                slot?.resume(with: result)
                slot = nil
            }
        }
        // Five seconds allows serve's three-second unload plus scheduling and
        // bounds even the EOF wait if a child inherited the output writer.
        DispatchQueue.global().asyncAfter(deadline: .now() + .seconds(5)) {
            resolve(.success(nil))
        }
        Task {
            let served = await serving.result
            do {
                try output.close()
                for try await answers in reader {
                    resolve(.success((served, answers)))
                }
            } catch {
                resolve(.failure(error))
            }
        }
    }
}

private func servingDescriptor(packageID: String, task: String) -> ModelPackageDescriptor {
    ModelPackageDescriptor(packageID: packageID, checkpointRevision: "r", assets: [], tokenizerHash: "",
        architecture: "a", precision: "p", backendABI: "b", adapterVersion: "v", supportedTaskKinds: [task],
        languages: [], inputLimit: 1, outputLimit: 0, installedBytes: 0, estimatedPeakBytes: 1)
}

private func servingDescriptor() throws -> ModelPackageDescriptor {
    let descriptor = servingDescriptor(packageID: "", task: "classification")
    return servingDescriptor(packageID: try descriptor.derivedPackageID(), task: "classification")
}

private struct RefusedLoadServingBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        RuntimeClassification(requestID: request.requestID, scores: [], coveredLabels: 0, truncated: false)
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.unsupportedPackage
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
#endif
