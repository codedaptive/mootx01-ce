// RecipeErrorTests.swift
//
// Peer to `Sources/CognitionKit/RecipeError.swift`: CognitionKit's
// single typed error enum (COGNITIONKIT_SPEC § 6). Asserts each case's
// `description` names the case and carries its payload (so a failure
// is diagnosable from the message alone), and that Equatable
// distinguishes payloads (so tests can assert the exact failure).

import Testing
import Foundation
import GeniusLocusKit
@testable import CognitionKit

@Suite("RecipeErrorTests")
struct RecipeErrorTests {

    @Test("missingCapability describes the capability")
    func missingCapabilityDescription() {
        let error = RecipeError.missingCapability(.synthesize)
        #expect(error.description.contains("missingCapability"))
        #expect(error.description.contains(NeuronKitCapability.synthesize.rawValue))
    }

    @Test("insufficientBranches describes minimum and provided")
    func insufficientBranchesDescription() {
        let error = RecipeError.insufficientBranches(minimum: 2, provided: 1)
        #expect(error.description.contains("insufficientBranches"))
        #expect(error.description.contains("2"))
        #expect(error.description.contains("1"))
    }

    @Test("duplicatePlanName describes the colliding name")
    func duplicatePlanNameDescription() {
        let error = RecipeError.duplicatePlanName("plan-a")
        #expect(error.description.contains("duplicatePlanName"))
        #expect(error.description.contains("plan-a"))
    }

    @Test("silentConceptLoss describes the branch and lost concepts")
    func silentConceptLossDescription() {
        let branchID = BranchID()
        let error = RecipeError.silentConceptLoss(
            branchID: branchID, lostConcepts: ["alpha", "beta"])
        #expect(error.description.contains("silentConceptLoss"))
        #expect(error.description.contains(branchID.uuidString))
        #expect(error.description.contains("alpha, beta"))
    }

    @Test("tournamentNoWinner describes the disqualified count")
    func tournamentNoWinnerDescription() {
        let error = RecipeError.tournamentNoWinner(disqualifiedCount: 3)
        #expect(error.description.contains("tournamentNoWinner"))
        #expect(error.description.contains("3"))
    }

    @Test("userConfirmationRequired describes the gated action")
    func userConfirmationRequiredDescription() {
        let error = RecipeError.userConfirmationRequired(action: "promote branch")
        #expect(error.description.contains("userConfirmationRequired"))
        #expect(error.description.contains("promote branch"))
    }

    // Equatable distinguishes payloads, so a test can assert the EXACT
    // failure (e.g. promoting a disqualified branch, not just "an error").
    @Test("equatable distinguishes cases and payloads")
    func equatableDistinguishesCasesAndPayloads() {
        #expect(RecipeError.duplicatePlanName("a") == RecipeError.duplicatePlanName("a"))
        #expect(RecipeError.duplicatePlanName("a") != RecipeError.duplicatePlanName("b"))
        #expect(
            RecipeError.insufficientBranches(minimum: 2, provided: 1)
                != RecipeError.tournamentNoWinner(disqualifiedCount: 1))
    }

    /// The DoS-guard refusals read byte for byte as Rust `RecipeError::TooManyPlans`
    /// displays them (SPEC § 6; twin `too_many_plans_description` in `error/tests.rs`).
    @Test("tooManyPlans describes the count and the maximum")
    func tooManyPlansDescription() {
        #expect(RecipeError.tooManyPlans(count: 21, maximum: 20).description
            == "RecipeError.tooManyPlans: 21 plans exceeds the maximum of 20.")
    }

    /// Twin `too_many_origin_entries_description` in `error/tests.rs`.
    @Test("tooManyOriginEntries describes the count and the maximum")
    func tooManyOriginEntriesDescription() {
        #expect(RecipeError.tooManyOriginEntries(count: 5001, maximum: 5000).description
            == "RecipeError.tooManyOriginEntries: 5001 origin entries exceeds the maximum of 5000.")
    }

    /// C2 — `invalidCap` carries the invalid value and its description names
    /// the case. Mirrors Rust `RecipeError::InvalidCap` via the
    /// `Display` implementation in `error/recipe_error_display.rs`.
    @Test("invalidCap describes the invalid cap value")
    func invalidCapDescription() {
        let errorNeg = RecipeError.invalidCap(value: -1)
        #expect(errorNeg.description.contains("invalidCap"),
                "description must name the case")
        #expect(errorNeg.description.contains("-1"),
                "description must carry the invalid value")

        let errorZero = RecipeError.invalidCap(value: 0)
        #expect(errorZero.description.contains("invalidCap"))
        #expect(errorZero.description.contains("0"))

        // Equatable parity.
        #expect(RecipeError.invalidCap(value: -1) == RecipeError.invalidCap(value: -1))
        #expect(RecipeError.invalidCap(value: -1) != RecipeError.invalidCap(value: -2))
        #expect(RecipeError.invalidCap(value: 0) != RecipeError.tournamentNoWinner(disqualifiedCount: 0))
    }

    /// `invalidConfiguration` names the configuration path and the reason,
    /// byte for byte as Rust `RecipeError::InvalidConfiguration` displays it.
    @Test("invalidConfiguration describes the parameter and the reason")
    func invalidConfigurationDescription() {
        let error = RecipeError.invalidConfiguration(parameter: "gather", reason: "names no source")
        #expect(error.description == "RecipeError.invalidConfiguration: gather names no source.")
        #expect(error == .invalidConfiguration(parameter: "gather", reason: "names no source"))
        #expect(error != .invalidConfiguration(parameter: "limit", reason: "names no source"))
    }

    /// Twin of Rust `anchor_not_recalled_equatable` (`error/tests.rs`): the same
    /// anchor id compares equal, a different one does not.
    @Test("AnchorNotInRecalledSetError equality follows the anchor id")
    func anchorNotRecalledEquatable() {
        #expect(AnchorNotInRecalledSetError(anchorID: "x") == AnchorNotInRecalledSetError(anchorID: "x"))
        #expect(AnchorNotInRecalledSetError(anchorID: "x") != AnchorNotInRecalledSetError(anchorID: "y"))
    }

    /// Twin of Rust `anchor_not_recalled_display_mirrors_swift` (`error/tests.rs`):
    /// the description is the Rust `Display` text byte for byte.
    @Test("AnchorNotInRecalledSetError describes the absent anchor as Rust displays it")
    func anchorNotRecalledDisplayMirrorsSwift() {
        #expect(String(describing: AnchorNotInRecalledSetError(anchorID: "abc-123"))
            == "AnchorNotInRecalledSetError: anchor drawer 'abc-123' not in recalled set")
    }
}
