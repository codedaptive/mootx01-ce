#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import GeniusLocusKit
import LatticeLib
import ModelRuntimeKit

/// Opt-in filing review over the exact installed classifier package used by
/// the process-wide classifier runtime. No weights load here, and no profile is invented.
public enum LatticeScorerBuilder {
    /// The FDC filing activation, nil when it is off or not configured. Its
    /// classifier package loads in the process's `mootai` child, which this
    /// installs from the `mootai` beside `executableURL`, the product
    /// executable the caller resolved (`ProcessModelRuntime.installMootAIChild`).
    public static func build(settingsDirectory: URL, executableURL: URL) -> LatticeScorerActivation? {
        build(settingsDirectory: settingsDirectory, executableURL: executableURL, mootai: ProcessModelRuntime.mootaiChild)
    }

    package static func build(settingsDirectory: URL, executableURL: URL,
                              mootai: ProcessModelRuntime.MootAIChildSlot) -> LatticeScorerActivation? {
        let config = settingsDirectory.appendingPathComponent("config.json")
        guard let data = try? Data(contentsOf: config),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let fact = root["fact_extraction"] as? [String: Any],
              let filing = root["fdc_scoring"] as? [String: Any],
              filing["enabled"] as? Bool == true,
              let model = fact["classifier_coreai_asset"] as? String, model.hasPrefix("/"),
              let tokenizer = fact["classifier_tokenizer"] as? String, tokenizer.hasPrefix("/"),
              let version = fact["classifier_version"] as? String, !version.isEmpty,
              let profile = filing["profile_id"] as? String, !profile.isEmpty,
              let policyRevision = filing["policy_revision"] as? String, !policyRevision.isEmpty,
              let threshold = filing["minimum_score"] as? Double,
              threshold.isFinite, (0...1).contains(threshold),
              let rank = filing["quality_rank"] as? Int, rank > 0,
              let catalog = FDC.labelSet(depth: 1, language: "en") else { return nil }
        do {
            let descriptor = try ProcessModelRuntime.classifierDescriptor(
                modelURL: URL(fileURLWithPath: model),
                tokenizerURL: URL(fileURLWithPath: tokenizer),
                checkpointRevision: version)
            ProcessModelRuntime.installMootAIChild(settingsDirectory: settingsDirectory,
                                                   executableURL: executableURL, into: mootai)
            let scorer = RuntimeLatticeScorer(manager: ProcessModelRuntime.manager(over: mootai),
                descriptor: descriptor, providerRecipeID: "gliclass-instruct-edge-fdc-filing-v1",
                taskRecipeID: "fdc-filing-labels-v1", policyProfileID: profile,
                ownerID: UUID().uuidString)
            return LatticeScorerActivation(scorer: scorer, catalog: catalog,
                policy: LatticeScorePolicy(catalogID: catalog.catalogID,
                    policyRevision: policyRevision, qualityRanks: [profile: rank],
                    minimumScoreByProfile: [profile: threshold]))
        } catch { return nil }
    }
}
#endif
