import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

/// The validation measure for the shipped Core AI judge packages (S-578 item
/// 5): per package, the activation step (`JudgeActivation`: the runtime
/// descriptor against the package's export receipt), then the reference-vector
/// gate, then the test set's accuracy at the package's cut against the lab
/// figures it shipped with, within the bound its run-B scores give.
/// `packageActivation` runs the activation step on its own. Inputs: `MOOT_JUDGE_SHIP_DIR` (the folder holding the
/// package folders) and `MOOT_JUDGE_TEST_SET` (the test.jsonl file), either
/// unset or empty skips; `MOOT_JUDGE_PACKAGES` (comma-separated package folder
/// names, default the int4 pair: `ShippedJudgePackage.names`) picks the
/// packages both tests run over. Serialized because model placements are
/// process-global and keep only the newest load per model. Rust twin: the onnx
/// pair in `rust-providers/tests/validation/`.
@Suite(.serialized) struct JudgePackageValidationTests {
    /// The activation step alone: the judge's runtime descriptor does not
    /// throw, its peak equals the package receipt's `measured_peak_bytes`, and
    /// is at least its installed bytes. Runs alone with
    /// `--filter packageActivation`, without the accuracy run.
    @Test(arguments: ShippedJudgePackage.names)
    func packageActivation(name: String) throws {
        guard let shipped = try ShippedJudgePackage.load(name: name) else { return }
        _ = try JudgeActivation.check(shipped.package, name: name)
    }

    @Test(arguments: ShippedJudgePackage.names)
    func packageAccuracy(name: String) async throws {
        guard let shipped = try ShippedJudgePackage.load(name: name) else { return }
        guard let labDirectory = shipped.labDirectory else {
            print("\(name): MOOT_JUDGE_LAB_DIR is unset or empty; validation skipped")
            return
        }
        let testSet = try JudgeTestSet(url: shipped.testSetURL)
        let record = try JudgeShipRecord(labDirectory: labDirectory)
        guard Set(testSet.rows.map(\.rowID)) == Set(record.runB.map(\.rowID)) else {
            throw JudgeValidationFailure("\(name): test set row ids differ from run_b_scores.jsonl row ids")
        }

        _ = try JudgeActivation.check(shipped.package, name: name)
        let placement = try await JudgeGate.run(shipped.package, labDirectory: labDirectory, name: name)
        let measured = try await JudgeAccuracy(shipped.package, rows: testSet.rows, name: name)

        let counts = "measured true_passed \(measured.truePassed) false_passed \(measured.falsePassed), "
            + "lab true_passed \(record.lab.truePassed) false_passed \(record.lab.falsePassed), "
            + "bound near_true \(record.nearTrue) near_false \(record.nearFalse)"
        let unit = placement.map {
            "unit requested \($0.requestedUnit.rawValue) actual \($0.unit.rawValue) fallback \($0.fallbackReason ?? "none")"
        } ?? "unit unrecorded"
        print("\(name): cut \(measured.cut), \(counts), \(unit)")
        #expect(abs(measured.truePassed - record.lab.truePassed) <= record.nearTrue
                && abs(measured.falsePassed - record.lab.falsePassed) <= record.nearFalse,
                "\(name): outside the bound: \(counts)")
    }
}
