#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders

@Suite struct ResidentNuExtractEngineTests {
    @Test(arguments: ["missing", "notInstalled"])
    func generateRefusesUnavailableAdapter(scenario: String) async throws {
        let base = try ResidentBaseStandIn()
        let engine = try residentTestEngine(base, result: scenario == "notInstalled" ? .notInstalled : .loaded)
        do {
            _ = try await engine.generate("abc", template: scenario == "missing" ? "absent" : "one")
            Issue.record("Expected adapter refusal")
        } catch let error as FactExtractionError {
            #expect(error == (scenario == "missing" ? .unavailable("no adapter for absent") : .unavailable("adapter a not installed")))
            #expect(base.calls.isEmpty)
        }
    }

    @Test func generateBindsRequestAndShapesInputs() async throws {
        let base = try ResidentBaseStandIn()
        let engine = try residentTestEngine(base)
        let budget = FactWorkBudget(maximumInputTokens: 8, maximumChunks: 1, maximumFacts: 1, deadlineUnixMilliseconds: 4102444800000)
        #expect(try await engine.generate("abc", template: "one", budget: budget) == "{\"a\":1}")
        let first = try #require(base.calls.first)
        #expect(first.kind == "prefill")
        #expect(first.request.adapterID == "a")
        #expect(first.request.renderedInput == Data("abc".utf8))
        #expect(first.request.maximumOutputTokens == 7)
        #expect(first.request.deadline == Date(timeIntervalSince1970: 4102444800))
        #expect(first.shapes == ["input_ids": [1, 8], "attention_mask": [1, 8], "position": [1]])
        #expect(first.values == ["input_ids": [97, 98, 99, 0, 0, 0, 0, 0], "attention_mask": [1, 1, 1, 0, 0, 0, 0, 0], "position": [2]])
        #expect(first.state == [7])
        let second = try #require(base.calls.dropFirst().first)
        #expect(second.kind == "decode")
        #expect(second.shapes == ["input_ids": [1, 1], "attention_mask": [1, 16], "cache_pos": [1]])
        #expect(second.values == ["input_ids": [1], "attention_mask": [1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "cache_pos": [3]])
        #expect(base.calls.map(\.state) == [[7], [8], [9], [10], [11], [12], [13]])
        #expect(base.calls.allSatisfy { $0.adapter == .named })
    }

    @Test func generateServesBaseOnZeroPath() async throws {
        let base = try ResidentBaseStandIn()
        let engine = try residentTestEngine(base, result: .notInstalled)
        #expect(try await engine.generate("abc", template: "plain") == "{\"a\":1}")
        #expect(try #require(base.calls.first).kind == "prefill")
        #expect(base.calls.allSatisfy { $0.adapter == .zero && $0.request.adapterID == "zero" })
    }

    @Test func generateZeroSkipsAdapterChoice() async throws {
        let base = try ResidentBaseStandIn()
        let engine = try residentTestEngine(base, result: .notInstalled)
        #expect(try await engine.generateZero("abc") == "{\"a\":1}")
        let first = try #require(base.calls.first)
        #expect(first.kind == "prefill")
        #expect(base.calls.allSatisfy { $0.adapter == .zero && $0.request.adapterID == "zero" })
        #expect(first.request.renderedInput == Data("abc".utf8))
        #expect(first.request.maximumOutputTokens == 7)
        #expect(first.shapes == ["input_ids": [1, 8], "attention_mask": [1, 8], "position": [1]])
        #expect(first.values == ["input_ids": [97, 98, 99, 0, 0, 0, 0, 0], "attention_mask": [1, 1, 1, 0, 0, 0, 0, 0], "position": [2]])
        #expect(first.state == [7])
        let second = try #require(base.calls.dropFirst().first)
        #expect(second.kind == "decode")
        #expect(second.shapes == ["input_ids": [1, 1], "attention_mask": [1, 16], "cache_pos": [1]])
        #expect(second.values == ["input_ids": [1], "attention_mask": [1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "cache_pos": [3]])
        #expect(base.calls.map(\.state) == [[7], [8], [9], [10], [11], [12], [13]])
    }

    @Test func generateRejectsPromptPastPrefillShape() async throws {
        let base = try ResidentBaseStandIn(kvMax: 32)
        let engine = try residentTestEngine(base)
        do {
            _ = try await engine.generate("abcdefghi", template: "one")
            Issue.record("Expected prefill shape refusal")
        } catch let error as FactExtractionError {
            #expect(error == .needsSubdivision("prompt exceeds the fixed prefill shape"))
            #expect(base.calls.isEmpty)
        }
    }

    @Test func generateReusesPrefixOnlyForSameAdapter() async throws {
        let base = try ResidentBaseStandIn()
        let engine = try residentTestEngine(base)
        #expect(try await engine.generate("abcdef", template: "one") == "{\"a\":1}")
        let firstID = try #require(base.calls.first?.request.requestID)
        let start = base.calls.count
        #expect(try await engine.generate("abcdeg", template: "one") == "{\"a\":1}")
        let reused = Array(base.calls.dropFirst(start))
        #expect(!reused.contains { $0.kind == "prefill" })
        #expect(reused.first?.request.deadline == .distantFuture)
        #expect(reused.first?.request.requestID != firstID)
        let next = base.calls.count
        #expect(try await engine.generate("abcdeh", template: "two") == "{\"a\":1}")
        let call = try #require(base.calls.dropFirst(next).first)
        #expect(call.kind == "prefill")
        #expect(call.request.adapterID == "b")
        #expect(call.state == [7])
        let zeroStart = base.calls.count
        #expect(try await engine.generateZero("abcdei") == "{\"a\":1}")
        let zero = try #require(base.calls.dropFirst(zeroStart).first)
        #expect(zero.kind == "prefill")
        #expect(zero.adapter == .zero)
        #expect(zero.state == [7])
        let reuseStart = base.calls.count
        #expect(try await engine.generateZero("abcdej") == "{\"a\":1}")
        let zeroReused = Array(base.calls.dropFirst(reuseStart))
        #expect(!zeroReused.isEmpty)
        #expect(!zeroReused.contains { $0.kind == "prefill" })
        #expect(zeroReused.allSatisfy { $0.adapter == .zero })
        let namedStart = base.calls.count
        #expect(try await engine.generate("abcdek", template: "one") == "{\"a\":1}")
        let named = try #require(base.calls.dropFirst(namedStart).first)
        #expect(named.kind == "prefill")
        #expect(named.adapter == .named)
        #expect(named.state == [7])
        #expect(try await engine.generateZero("abcdel") == "{\"a\":1}")
        #expect(base.calls.last?.request.adapterID == "zero")
        #expect(base.calls.last?.adapter == .zero)
        let namedZeroStart = base.calls.count
        #expect(try await engine.generate("abcdem", template: "zero") == "{\"a\":1}")
        let namedZero = try #require(base.calls.dropFirst(namedZeroStart).first)
        #expect(namedZero.kind == "prefill")
        #expect(namedZero.adapter == .named)
        #expect(namedZero.request.adapterID == "zero")
        #expect(namedZero.state == [7])
    }

    @Test(arguments: ["thrownDecode", "missingLogits"])
    func generatePrefillsAgainAfterFailedStep(scenario: String) async throws {
        let base = try ResidentBaseStandIn()
        if scenario == "thrownDecode" {
            base.failure = RuntimeFailure.inferenceFailed
            base.failureKind = "decode"
            base.failOnce = true
        } else {
            base.noLogitsKind = "decode"
        }
        let engine = try residentTestEngine(base)
        do {
            _ = try await engine.generate("abcdef", template: "one")
            Issue.record("Expected decode failure")
        } catch {
            let expected = scenario == "thrownDecode" ? "inferenceFailed" : "NuExtract resident step returned no logits"
            #expect(error as? FactExtractionError == .inferenceFailed(expected))
        }
        #expect(base.calls.map(\.kind) == ["prefill", "decode"])
        base.cursor = 0
        let start = base.calls.count
        #expect(try await engine.generate("abcdeg", template: "one") == "{\"a\":1}")
        let first = try #require(base.calls.dropFirst(start).first)
        #expect(first.kind == "prefill")
        #expect(first.state == [7])
    }

    @Test(arguments: [false, true])
    func generateUsesExtendOnlyWhenLaidOut(extend: Bool) async throws {
        let base = try ResidentBaseStandIn(extend: extend ? 2 : nil)
        let engine = try residentTestEngine(base)
        #expect(try await engine.generate("abcdef", template: "one") == "{\"a\":1}")
        let start = base.calls.count
        #expect(try await engine.generate("abcdeg", template: "one") == "{\"a\":1}")
        let reused = Array(base.calls.dropFirst(start))
        #expect(reused.contains { $0.kind == "extend" } == extend)
        if extend {
            let call = try #require(reused.first)
            #expect(call.shapes == ["input_ids": [1, 2], "attention_mask": [1, 16], "start": [1], "position": [1]])
            #expect(call.values == ["input_ids": [103, 0], "attention_mask": [1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "start": [5], "position": [0]])
        }
    }

    @Test(arguments: ["deadline", "refusal", "other"])
    func mapsStepFailures(scenario: String) async throws {
        let base = try ResidentBaseStandIn()
        switch scenario {
        case "deadline": base.failure = RuntimeFailure.deadlineExceeded
        case "refusal": base.failure = LoRARefusal.resourceDenied(adapter: "a")
        default: base.failure = RuntimeFailure.inferenceFailed
        }
        let engine = try residentTestEngine(base)
        do {
            _ = try await engine.generate("abc", template: "one")
            Issue.record("Expected step failure")
        } catch let error as FactExtractionError {
            switch scenario {
            case "deadline": #expect(error == .timedOut("shaped generation deadline elapsed"))
            case "refusal": #expect(error == .unavailable("adapter a does not fit the memory budget"))
            default: #expect(error == .inferenceFailed("inferenceFailed"))
            }
        }
    }
}
#endif
