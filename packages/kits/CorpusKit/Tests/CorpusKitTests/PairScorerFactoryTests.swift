// The factory's failure contract (same order as the span encoder factory; this file),
// the Core AI batch input planning for pairs (CoreAIPairInferenceInputTests.swift), the
// fixedLength clamp branch with a fake inference (no model files needed;
// PairScorerFactoryFakeClampTests.swift), and, when the packaged assets are
// present, the loaded classifier's logits against the lab's reference fixture
// (PackagedCrossEncoderTests.swift, PairScorerFactorySeamTests.swift).
// Assets are never in git: set `MOOT_CROSS_ENCODER_ASSETS` to a build-all
// output root (with `apple/` and `linux/`) to enable the last suite; it skips
// otherwise.
//
// Failure modes: a throw of the wrong class (the lifecycle's one log line
// would name the wrong cause), padding that leaks into the attention mask,
// a converted classifier whose logits drift from the PyTorch reference or
// rank its pairs differently.

import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("PairScorerFactory failure contract", .scratchDirectory)
struct PairScorerFactoryTests {

    /// CROSSENCODER_INTERFACE:366; twin: pair_scorer_factory_tests.rs a_refusing_admission_ledger_stops_the_pair_build_before_the_model_loads.
    @Test func aRefusingAdmissionLedgerStopsThePairBuildBeforeTheModelLoads() async throws {
        enum Refusal: Error, CustomStringConvertible { case overBudget; var description: String { "over budget" } }
        actor Releases { var ids: [String] = []; func add(_ id: String) { ids.append(id) } }
        let dir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let vocab = Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n".utf8)
        try vocab.write(to: dir.appendingPathComponent("vocab.txt"))
        let matching = CrossEncoderProfile(modelID: "fake-cross", modelVersion: "0",
            tokenizerHash: SpanEncoderFactory.hexDigest(of: vocab), maxSequence: 512,
            pool: 50, head: 30, spans: 3, rrfK: 60)
        let releases = Releases()
        let accounting = RuntimeModelAccountingContext(ownerID: "refusing-ledger",
            register: { _ in throw Refusal.overBudget }, release: { await releases.add($0) })
        do {
            _ = try await PairScorerFactory.make(profile: matching, modelDirectory: dir, runtimeAccounting: accounting)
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
            .appendingPathComponent("pair-factory-missing-\(UUID().uuidString)")
        do {
            _ = try await PairScorerFactory.make(profile: .minilmL6, modelDirectory: missing)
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
        let dir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let vocab = Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n".utf8)
        try vocab.write(to: dir.appendingPathComponent("vocab.txt"))
        do {
            _ = try await PairScorerFactory.make(profile: .minilmL6, modelDirectory: dir)
            Issue.record("factory must throw on a hash mismatch")
        } catch let error as EncoderError {
            #expect(error == .tokenizerMismatch(
                expected: CrossEncoderProfile.minilmL6.tokenizerHash,
                actual: SpanEncoderFactory.hexDigest(of: vocab)))
        } catch {
            Issue.record("expected EncoderError, got \(error)")
        }
    }

    @Test("matching vocab hash but no compiled classifier is modelUnavailable (hash check runs first)")
    func matchingHashNoModel() async throws {
        let dir = try Self.scratchDirectory()
        defer { try? FileManager.default.removeItem(at: dir) }
        let vocab = Data("[PAD]\n[UNK]\n[CLS]\n[SEP]\nhello\n".utf8)
        try vocab.write(to: dir.appendingPathComponent("vocab.txt"))
        let matching = CrossEncoderProfile(
            modelID: "fake-cross", modelVersion: "0",
            tokenizerHash: SpanEncoderFactory.hexDigest(of: vocab),
            maxSequence: 512, pool: 50, head: 30, spans: 3, rrfK: 60)
        do {
            _ = try await PairScorerFactory.make(profile: matching, modelDirectory: dir)
            Issue.record("factory must throw when no model file exists")
        } catch let error as EncoderError {
            guard case .modelUnavailable = error else {
                Issue.record("expected modelUnavailable, got \(error)"); return
            }
        } catch {
            Issue.record("expected EncoderError, got \(error)")
        }
    }
}
