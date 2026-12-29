// The span encoder factory's failure contract.
//
// Failure mode: a factory throw of the wrong class (the lifecycle's one log
// line would then name the wrong cause).

import Testing
import Foundation
import SynapseKit
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("SpanEncoderFactory — failure contract", .scratchDirectory)
struct SpanEncoderFactoryTests {

    private func scratchDirectory() throws -> URL {
        let url = TestScratch.directory
            .appendingPathComponent("enc-factory-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    /// INTERFACE:4741-4743, :4790-4791; twin: span_encoder_factory_tests.rs a_refusing_admission_ledger_stops_the_build_before_the_model_loads.
    @Test func aRefusingAdmissionLedgerStopsTheBuildBeforeTheModelLoads() async throws {
        enum Refusal: Error, CustomStringConvertible { case overBudget; var description: String { "over budget" } }
        actor Releases { var ids: [String] = []; func add(_ id: String) { ids.append(id) } }
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let vocab = Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n".utf8)
        try vocab.write(to: dir.appendingPathComponent("vocab.txt"))
        let matching = EncoderModelSpec(modelID: "fake", modelVersion: "0", dim: 384,
            queryPrefix: "", docPrefix: "", pooling: .mean, tokenizerHash: SpanEncoderFactory.hexDigest(of: vocab),
            windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 256)
        let releases = Releases()
        let accounting = RuntimeModelAccountingContext(ownerID: "refusing-ledger",
            register: { _ in throw Refusal.overBudget }, release: { await releases.add($0) })
        do {
            _ = try await SpanEncoderFactory.make(spec: matching, modelDirectory: dir, runtimeAccounting: accounting)
            Issue.record("admission refusal must fail the load")
        } catch let EncoderError.loadFailed(message) {
            #expect(message.contains("runtime resource admission failed"))
            #expect(message.contains("over budget"))
        } catch { Issue.record("expected loadFailed, got \(error)") }
        #expect(await releases.ids.isEmpty)
    }

    @Test("missing model directory is modelUnavailable")
    func missingDirectory() async {
        let missing = TestScratch.directory
            .appendingPathComponent("enc-factory-missing-\(UUID().uuidString)")
        do {
            _ = try await SpanEncoderFactory.make(spec: .floor, modelDirectory: missing)
            Issue.record("factory must throw for a missing directory")
        } catch let error as EncoderError {
            guard case .modelUnavailable = error else {
                Issue.record("expected modelUnavailable, got \(error)"); return
            }
        } catch {
            Issue.record("expected EncoderError, got \(error)")
        }
    }

    @Test("vocab hash disagreement is tokenizerMismatch carrying the real digest")
    func hashMismatch() async throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let vocab = Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n".utf8)
        try vocab.write(to: dir.appendingPathComponent("vocab.txt"))
        do {
            _ = try await SpanEncoderFactory.make(spec: .floor, modelDirectory: dir)
            Issue.record("factory must throw on a hash mismatch")
        } catch let error as EncoderError {
            #expect(error == .tokenizerMismatch(
                expected: EncoderModelSpec.floor.tokenizerHash,
                actual: SpanEncoderFactory.hexDigest(of: vocab)))
        } catch {
            Issue.record("expected EncoderError, got \(error)")
        }
    }

    @Test("matching vocab hash but no compiled model is modelUnavailable (hash check runs first)")
    func matchingHashNoModel() async throws {
        let dir = try scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let vocab = Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n".utf8)
        try vocab.write(to: dir.appendingPathComponent("vocab.txt"))
        let matching = EncoderModelSpec(
            modelID: "fake-w60", modelVersion: "0", dim: 384, queryPrefix: "", docPrefix: "",
            pooling: .mean, tokenizerHash: SpanEncoderFactory.hexDigest(of: vocab),
            windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 256)
        do {
            _ = try await SpanEncoderFactory.make(spec: matching, modelDirectory: dir)
            Issue.record("factory must throw when no model file exists")
        } catch let error as EncoderError {
            guard case .modelUnavailable = error else {
                Issue.record("expected modelUnavailable, got \(error)"); return
            }
        } catch {
            Issue.record("expected EncoderError, got \(error)")
        }
    }

    @Test("hexDigest is lowercase SHA-256 hex")
    func hexDigestKnownAnswer() {
        // sha256("abc") — the FIPS 180 known answer.
        #expect(SpanEncoderFactory.hexDigest(of: Data("abc".utf8))
            == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    }
}
