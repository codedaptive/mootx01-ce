#if os(macOS) && canImport(CoreAI)
import AriaMCP
import ContextDistillLib
import Foundation
import GeniusLocusKit
import ModelRuntimeKit
import ModelRuntimeKitProviders

/// Explicitly configured learned recall. No model load occurs at activation.
public enum RecallCompressionBuilder {
    public static func build(settingsDirectory: URL, executableURL: URL,
                             physicalMemoryBytes: UInt64 = ProcessInfo.processInfo.physicalMemory) -> (any TokenScorer)? {
        build(settingsDirectory: settingsDirectory, executableURL: executableURL,
              physicalMemoryBytes: physicalMemoryBytes, mootai: ProcessModelRuntime.mootaiChild)
    }

    package static func build(settingsDirectory: URL, executableURL: URL?, physicalMemoryBytes: UInt64,
                              mootai: ProcessModelRuntime.MootAIChildSlot,
                              inProcessOnly: Bool = false) -> (any TokenScorer)? {
        let config = settingsDirectory.appendingPathComponent("config.json")
        guard let data = try? Data(contentsOf: config),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let configured = root["recall_compression"] as? [String: Any],
              configured["enabled"] as? Bool == true else { return nil }
        if inProcessOnly || executableURL == nil { return nil }
        guard configured["model"] == nil || configured["model"] is String else {
            return UnavailableRecallScorer(reason: "recall compression model preference must be a string")
        }
        let selection = configured["model"] as? String ?? "auto"
        if selection == "mootdd" { return nil }
        let profile: LLMLinguaProfile
        if selection == "auto" {
            guard let automatic = LLMLinguaProfile.automatic(
                physicalMemoryBytes: physicalMemoryBytes, isIOS: false) else { return nil }
            profile = automatic
        } else if let explicit = LLMLinguaProfile(rawValue: selection) {
            profile = explicit
        } else {
            return UnavailableRecallScorer(reason: "unknown recall compression model preference")
        }
        var settings = configured
        if let profiles = configured["profiles"] as? [String: Any],
           let installed = profiles[profile.rawValue] as? [String: Any] {
            guard installed["coreai_asset"] is String, installed["tokenizer_json"] is String else {
                return UnavailableRecallScorer(reason: "selected \(profile.rawValue) profile has no installed model/tokenizer")
            }
            settings.merge(installed) { _, selected in selected }
        } else if selection == "auto" {
            // Never reinterpret one top-level BERT asset as XLM merely because
            // this installation moved to a machine with more RAM.
            return UnavailableRecallScorer(reason: "automatic \(profile.rawValue) profile is not installed")
        }
        // "w8a16" is the single-graph GPU package; "fp16" is the split Neural Engine
        // package. A settings file with no precision key is the w8a16 export.
        let precision = settings["precision"] as? String ?? "w8a16"
        guard let asset = settings["coreai_asset"] as? String,
              let tokenizer = settings["tokenizer_json"] as? String,
              let budgetTokenizer = settings["budget_tokenizer"] as? String,
              let version = settings["version"] as? String,
              ["w8a16", "fp16"].contains(precision),
              [asset, tokenizer, budgetTokenizer].allSatisfy({ $0.hasPrefix("/") }),
              !version.isEmpty else {
            return UnavailableRecallScorer(reason: "invalid or missing LLMLingua package settings (precision w8a16 or fp16)")
        }
        do {
            let budgetURL = URL(fileURLWithPath: budgetTokenizer)
            let descriptor = try ProcessModelRuntime.llmlinguaDescriptor(
                modelURL: URL(fileURLWithPath: asset),
                tokenizerURL: URL(fileURLWithPath: tokenizer),
                budgetTokenizerURL: budgetURL,
                checkpointRevision: version, profile: profile, precision: precision)
            if let executableURL {
                ProcessModelRuntime.installMootAIChild(settingsDirectory: settingsDirectory,
                                                       executableURL: executableURL, into: mootai)
            }
            let counter = try LLMLinguaBudgetTokenizer(ranksURL: budgetURL)
            return try LLMLinguaRuntimeTokenScorer(manager: ProcessModelRuntime.manager(over: mootai),
                descriptor: descriptor, tokenizerURL: URL(fileURLWithPath: tokenizer),
                ownerID: UUID().uuidString, wordBudgetCounter: { try counter.count($0) })
        } catch {
            return UnavailableRecallScorer(reason: "LLMLingua package activation failed: \(error)")
        }
    }
    public static func activate(settingsDirectory: URL, executableURL: URL, estate: EstateHandle) async {
        await activate(settingsDirectory: settingsDirectory, executableURL: executableURL, estate: estate,
                       mootai: ProcessModelRuntime.mootaiChild)
    }

    package static func activate(settingsDirectory: URL, executableURL: URL?, estate: EstateHandle,
                                 mootai: ProcessModelRuntime.MootAIChildSlot, inProcessOnly: Bool = false) async {
        guard let scorer = build(settingsDirectory: settingsDirectory, executableURL: executableURL,
                                 physicalMemoryBytes: ProcessInfo.processInfo.physicalMemory, mootai: mootai,
                                 inProcessOnly: inProcessOnly) else {
            await RecallTokenScorerRegistry.shared.deactivate(for: estate)
            return
        }
        await RecallTokenScorerRegistry.shared.activate(scorer, for: estate)
    }
}

/// Retain requested-on state and return the cause in the compression receipt.
/// Missing assets do not silently turn a user's preference off.
private struct UnavailableRecallScorer: TokenScorer {
    struct Failure: Error, CustomStringConvertible {
        let description: String
    }
    let reason: String
    func countBudgetTokens(_ text: String) async throws -> Int? { throw Failure(description: reason) }
    func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        throw Failure(description: reason)
    }
}
#endif
