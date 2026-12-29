import Foundation
import GeniusLocusKit
import NeuronKit

/// The NeuronKit calls a recipe makes on the GeniusLocusKit actor that tests
/// replace (S-379). Each recipe that makes one holds an internal stored hook
/// whose default is the matching `production…` value here, which calls the
/// NeuronKit function with every argument unchanged. Production never sets a
/// hook; tests set one through `@testable import CognitionKit` so the recipe's
/// own sequencing runs without an open estate.
enum RecipeHooks {

    /// `hybridRecall(_:handle:on:now:tuning:cueTerms:scoredLane:)`, its
    /// arguments in that order.
    typealias HybridRecall = @Sendable (
        RecallFrame, EstateHandle, GeniusLocusKit, Date, RecallFrameTuning, [String], ScoredLane?
    ) async throws -> HybridRecallStream

    /// NeuronKit's `RecallStream`, named here because a file that also imports
    /// LocusKit sees LocusKit's `RecallStream` too and cannot spell this one.
    typealias HybridRecallStream = RecallStream

    /// `NeuronKit.deriveBranch(name:from:in:now:)`, its arguments in that order.
    typealias DeriveBranch = @Sendable (
        String, EstateHandle, GeniusLocusKit, Date
    ) async throws -> any BranchHandle

    /// `NeuronKit.promoteBranch(_:replacing:in:now:)`, its arguments in that order.
    typealias PromoteBranch = @Sendable (
        any BranchHandle, EstateHandle, GeniusLocusKit, Date
    ) async throws -> Void

    /// The production hybrid recall: NeuronKit's `hybridRecall` on the kit.
    static let productionHybridRecall: HybridRecall = { frame, handle, kit, now, tuning, cueTerms, scoredLane in
        try await hybridRecall(
            frame, handle: handle, on: kit, now: now,
            tuning: tuning, cueTerms: cueTerms, scoredLane: scoredLane)
    }

    /// The production branch derivation: `NeuronKit.deriveBranch` on the kit.
    static let productionDeriveBranch: DeriveBranch = { name, estate, kit, now in
        try await NeuronKit.deriveBranch(name: name, from: estate, in: kit, now: now)
    }

    /// The production promotion: `NeuronKit.promoteBranch` on the kit.
    static let productionPromoteBranch: PromoteBranch = { branch, estate, kit, now in
        try await NeuronKit.promoteBranch(branch, replacing: estate, in: kit, now: now)
    }
}
