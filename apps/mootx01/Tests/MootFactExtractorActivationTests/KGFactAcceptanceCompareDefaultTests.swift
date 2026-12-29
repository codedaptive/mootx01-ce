import FactExtractionKit
import Foundation
import Testing

/// A temporary root for compare-script selection: a lab folder holding a
/// regular `extractor/acceptance_compare.py`, and bundle paths under the root.
/// Tests inject their environments; the process's is never changed.
private struct CompareFixture {
    /// Bundle paths under `runs` and elsewhere check that script selection
    /// depends on the configured lab, not the bundle's directory layout.
    static let runsBundle = "runs/extractor/acceptance/b"
    static let elsewhereBundle = "elsewhere/one/two/b"

    let root: URL

    init() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("kgf-compare-\(UUID().uuidString)")
        try makeFile("lab/extractor/acceptance_compare.py")
    }

    var lab: URL { root.appendingPathComponent("lab") }
    var labScript: URL { lab.appendingPathComponent("extractor/acceptance_compare.py") }

    /// A regular file under the root, with its folders; its content is never run.
    @discardableResult
    func makeFile(_ relative: String) throws -> URL {
        let url = root.appendingPathComponent(relative)
        try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("# fixture: never executed\n".utf8).write(to: url)
        return url
    }

    /// The compare script `read` selects under `variables`, for a bundle at
    /// `bundleFolder` under the root (the manifest is always set), as a
    /// standardized path.
    func compareScript(_ variables: [String: String], bundleFolder: String = CompareFixture.runsBundle) -> String? {
        let environment = ["KGF_ACCEPTANCE_BUNDLE": root.appendingPathComponent(bundleFolder).path,
                           "KGF_ACCEPTANCE_MANIFEST": root.appendingPathComponent("models.json").path]
            .merging(variables) { _, new in new }
        return AcceptanceEnvironment.read(environment: environment)
            .compareScript?.standardizedFileURL.path
    }

    func remove() { try? FileManager.default.removeItem(at: root) }
}

/// The compare-script selection from the environment, and its skip line,
/// without the harness's environment gate.
@Suite("KGFact acceptance compare default")
struct KGFactAcceptanceCompareDefaultTests {
    @Test("KGF_MODEL_LAB names the lab whose extractor/acceptance_compare.py is the compare script, wherever the bundle is")
    func compareScriptUsesConfiguredLabRoot() throws {
        let fixture = try CompareFixture()
        defer { fixture.remove() }
        for bundleFolder in [CompareFixture.runsBundle, CompareFixture.elsewhereBundle] {
            #expect(fixture.compareScript(["KGF_MODEL_LAB": fixture.lab.path], bundleFolder: bundleFolder)
                == fixture.labScript.standardizedFileURL.path)
        }
    }

    @Test("A nonempty KGF_ACCEPTANCE_COMPARE is the compare script, whether KGF_MODEL_LAB is unset, empty or configured")
    func compareScriptExplicitOverrideWins() throws {
        let fixture = try CompareFixture()
        defer { fixture.remove() }
        let override = try fixture.makeFile("override/compare.py")
        let expected = override.standardizedFileURL.path
        #expect(fixture.compareScript(["KGF_ACCEPTANCE_COMPARE": override.path]) == expected)
        #expect(fixture.compareScript(["KGF_ACCEPTANCE_COMPARE": override.path, "KGF_MODEL_LAB": ""]) == expected)
        #expect(fixture.compareScript(["KGF_ACCEPTANCE_COMPARE": override.path, "KGF_MODEL_LAB": fixture.lab.path]) == expected)
    }

    @Test("An empty KGF_ACCEPTANCE_COMPARE is no override: the lab's compare script is selected")
    func compareScriptEmptyOverrideFallsBackToLab() throws {
        let fixture = try CompareFixture()
        defer { fixture.remove() }
        #expect(fixture.compareScript(["KGF_ACCEPTANCE_COMPARE": "", "KGF_MODEL_LAB": fixture.lab.path])
            == fixture.labScript.standardizedFileURL.path)
    }

    @Test("With no KGF_MODEL_LAB and no override there is no compare script, even beside the bundle")
    func compareScriptUnsetLabSkipsComparison() throws {
        let fixture = try CompareFixture()
        defer { fixture.remove() }
        try fixture.makeFile("runs/extractor/acceptance/acceptance_compare.py")
        try fixture.makeFile("elsewhere/one/two/acceptance_compare.py")
        #expect(fixture.compareScript([:]) == nil)
        #expect(fixture.compareScript([:], bundleFolder: CompareFixture.elsewhereBundle) == nil)
    }

    @Test("An empty KGF_MODEL_LAB names no lab, alone or with an empty KGF_ACCEPTANCE_COMPARE: there is no compare script")
    func compareScriptEmptyLabSkipsComparison() throws {
        let fixture = try CompareFixture()
        defer { fixture.remove() }
        #expect(fixture.compareScript(["KGF_MODEL_LAB": ""]) == nil)
        #expect(fixture.compareScript(["KGF_ACCEPTANCE_COMPARE": "", "KGF_MODEL_LAB": ""]) == nil)
    }

    @Test("A nonempty KGF_ACCEPTANCE_COMPARE naming no file is no compare script, even when the lab has one")
    func compareScriptMissingOverrideDoesNotFallBack() throws {
        let fixture = try CompareFixture()
        defer { fixture.remove() }
        let missing = fixture.root.appendingPathComponent("absent/compare.py").path
        #expect(fixture.compareScript(["KGF_ACCEPTANCE_COMPARE": missing, "KGF_MODEL_LAB": fixture.lab.path]) == nil)
    }

    @Test("A KGF_ACCEPTANCE_COMPARE naming a directory is no compare script, even when the lab has one")
    func compareScriptDirectoryOverrideDoesNotFallBack() throws {
        let fixture = try CompareFixture()
        defer { fixture.remove() }
        #expect(fixture.compareScript(["KGF_ACCEPTANCE_COMPARE": fixture.lab.path, "KGF_MODEL_LAB": fixture.lab.path]) == nil)
    }

    @Test("A missing compare path or a directory yields a skip line; an existing file yields none")
    func compareScriptMissingFileIsReported() {
        let missing = URL(fileURLWithPath: "/nonexistent/lab/extractor/acceptance_compare.py")
        #expect(AcceptanceEnvironment.compareSkipLine(compare: missing)
            == "kgf_acceptance: acceptance_compare.py skipped: no file at \(missing.path) (set KGF_ACCEPTANCE_COMPARE)")
        #expect(AcceptanceEnvironment.compareSkipLine(compare: URL(fileURLWithPath: #filePath)) == nil)
        #expect(AcceptanceEnvironment.compareSkipLine(compare: URL(fileURLWithPath: #filePath).deletingLastPathComponent()) != nil)
    }
}
