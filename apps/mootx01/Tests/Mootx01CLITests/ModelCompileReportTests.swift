import Foundation
import ModelRuntimeKit
import Testing
@testable import mootx01

@Suite("model compile report")
struct ModelCompileReportTests {
    typealias SuffixRow = (output: String, termination: ModelCompileReport.Termination, suffix: String, leaf: String,
                           units: [ModelComputeUnit])

    static let suffixRows: [SuffixRow] = [
        (output: "compiling m on neural-engine\nm on neural-engine: compiled\ncompiling m on gpu\nm on gpu: already compiled\ncompiling m on cpu\nm on cpu: nothing to compile\n",
         termination: .exited(0),
         suffix: "; compile: m on neural-engine: compiled, m on gpu: already compiled, m on cpu: nothing to compile",
         leaf: "kgf-finders", units: ModelComputeUnit.allCases),
        (output: "compiling m on neural-engine\nm on neural-engine: failed, engine refused\ncompiling m on gpu\n",
         termination: .exited(1),
         suffix: "; compile: m on neural-engine: failed, engine refused, m on gpu: failed, mootai exited (1), kgf-finders on neural-engine: failed, mootai exited (1), kgf-finders on gpu: failed, mootai exited (1), kgf-finders on cpu: failed, mootai exited (1)",
         leaf: "kgf-finders", units: ModelComputeUnit.allCases),
        (output: "compiling m on neural-engine\n",
         termination: .signal(9),
         suffix: "; compile: m on neural-engine: failed, mootai exited (signal 9), kgf-finders on neural-engine: failed, mootai exited (signal 9), kgf-finders on gpu: failed, mootai exited (signal 9), kgf-finders on cpu: failed, mootai exited (signal 9)",
         leaf: "kgf-finders", units: ModelComputeUnit.allCases),
        (output: "compiling A on neural-engine\nA on neural-engine: compiled\ncompiling A on gpu\nA on gpu: compiled\ncompiling B on neural-engine\nB on neural-engine: compiled\ncompiling B on gpu\n",
         termination: .exited(1),
         suffix: "; compile: A on neural-engine: compiled, A on gpu: compiled, B on neural-engine: compiled, B on gpu: failed, mootai exited (1), kgf-finders on neural-engine: failed, mootai exited (1), kgf-finders on gpu: failed, mootai exited (1), kgf-finders on cpu: failed, mootai exited (1)",
         leaf: "kgf-finders", units: ModelComputeUnit.allCases),
        (output: "compiling kgf-judge on neural-engine\nkgf-judge on neural-engine: compiled\ncompiling kgf-judge on gpu\n",
         termination: .exited(1),
         suffix: "; compile: kgf-judge on neural-engine: compiled, kgf-judge on gpu: failed, mootai exited (1), kgf-judge on cpu: failed, mootai exited (1)",
         leaf: "kgf-judge", units: ModelComputeUnit.allCases),
        (output: "",
         termination: .launchFailed("no such file"),
         suffix: "; compile: kgf-finders on neural-engine: failed, mootai exited (no such file), kgf-finders on gpu: failed, mootai exited (no such file), kgf-finders on cpu: failed, mootai exited (no such file)",
         leaf: "kgf-finders", units: ModelComputeUnit.allCases),
        (output: "",
         termination: .launchFailed("no such file"),
         suffix: "; compile: kgf-tiny on gpu: failed, mootai exited (no such file), kgf-tiny on cpu: failed, mootai exited (no such file)",
         leaf: "kgf-tiny", units: [.gpu, .cpu]),
    ]

    @Test("mootai's output and termination make the package line's suffix", arguments: Self.suffixRows)
    func reportSuffix(row: SuffixRow) {
        let report = ModelCompileReport(packageDirectory: URL(fileURLWithPath: "/s/models/\(row.leaf)", isDirectory: true),
                                        units: row.units, output: row.output, termination: row.termination)
        #expect(report.suffix == row.suffix)
    }

    @Test("A finder, judge or extractor in place gets its compile report; others are never compiled", arguments: [
        (ModelInstallOutcome.installed(id: "kgf-finders", directory: URL(fileURLWithPath: "/s/models/kgf-finders"), weightsID: "w1"),
         "kgf-finders", ModelsManifest.Kind.finder, nil,
         "✓ kgf-finders: installed at /s/models/kgf-finders (weights w1); compile: kgf-finders on neural-engine: failed, "
            + "mootai exited (1), kgf-finders on gpu: failed, mootai exited (1), kgf-finders on cpu: failed, mootai exited (1)",
         ["/s/models/kgf-finders - neural-engine,gpu,cpu"]),
        (.unchanged(id: "kgf-judge"), "kgf-judge", .judge, "/s/models/kgf-finders",
         "✓ kgf-judge: already installed from the same tarball; compile: kgf-judge on neural-engine: failed, mootai exited (1), "
            + "kgf-judge on gpu: failed, mootai exited (1), kgf-judge on cpu: failed, mootai exited (1)",
         ["/s/models/kgf-judge /s/models/kgf-finders neural-engine,gpu,cpu"]),
        (.installed(id: "kgf-tiny", directory: URL(fileURLWithPath: "/s/models/kgf-tiny"), weightsID: "w1"), "kgf-tiny",
         .extractor, nil,
         "✓ kgf-tiny: installed at /s/models/kgf-tiny (weights w1); compile: kgf-tiny on gpu: failed, mootai exited (1), "
            + "kgf-tiny on cpu: failed, mootai exited (1)",
         ["/s/models/kgf-tiny - gpu,cpu"]),
        (.refused(id: "kgf-finders", reason: "bad"), "kgf-finders", .finder, nil, "✗ kgf-finders: refused, bad", []),
        (.skipped(id: "kgf-judge", reason: "onnx"), "kgf-judge", .judge, "/s/models/kgf-finders", "- kgf-judge: skipped, onnx", []),
    ] as [(ModelInstallOutcome, String, ModelsManifest.Kind, String?, String, [String])])
    func lineAfterOutcome(outcome: ModelInstallOutcome, id: String, kind: ModelsManifest.Kind, selector: String?, line: String,
                          calls: [String]) async {
        let made = Calls()
        let installer = Self.installer(made: made, script: [("", .exited(1))])
        #expect(await installer.line(after: outcome, entry: Self.entry(id: id, kind: kind),
                                     selectorDirectory: selector.map { URL(fileURLWithPath: $0, isDirectory: true) }) == line)
        #expect(await made.made == calls)
    }

    @Test("A GPU unit barred by an engine refusal is compiled again once, on the GPU alone", arguments: [
        ("a", ModelsManifest.Kind.finder, nil,
         [("A on neural-engine: compiled\nA on gpu: compiled\nA on cpu: compiled\n", .exited(0))],
         "✓ kgf-finders: installed at /s/models/kgf-finders (weights w1); compile: A on neural-engine: compiled, "
            + "A on gpu: compiled, A on cpu: compiled",
         ["/s/models/kgf-finders - neural-engine,gpu,cpu"]),
        ("b", .finder, nil,
         [("A on neural-engine: compiled\nA on gpu: barred by an engine refusal\nA on cpu: compiled\n", .exited(0)),
          ("A on gpu: compiled\n", .exited(0))],
         "✓ kgf-finders: installed at /s/models/kgf-finders (weights w1); compile: A on neural-engine: compiled, "
            + "A on gpu: compiled, A on cpu: compiled",
         ["/s/models/kgf-finders - neural-engine,gpu,cpu", "/s/models/kgf-finders - gpu"]),
        ("c", .finder, nil,
         [("A on neural-engine: compiled\nA on gpu: compiled\nA on cpu: compiled\nB on neural-engine: compiled\n"
            + "B on gpu: barred by an engine refusal\nB on cpu: compiled\n", .exited(0)),
          ("A on gpu: already compiled\nB on gpu: compiled\n", .exited(0))],
         "✓ kgf-finders: installed at /s/models/kgf-finders (weights w1); compile: A on neural-engine: compiled, "
            + "A on gpu: compiled, A on cpu: compiled, B on neural-engine: compiled, B on gpu: compiled, B on cpu: compiled",
         ["/s/models/kgf-finders - neural-engine,gpu,cpu", "/s/models/kgf-finders - gpu"]),
        ("d", .finder, nil,
         [("A on neural-engine: compiled\nA on gpu: barred by an engine refusal\nA on cpu: compiled\n", .exited(0)),
          ("compiling A on gpu\n", .exited(1))],
         "✓ kgf-finders: installed at /s/models/kgf-finders (weights w1); compile: A on neural-engine: compiled, "
            + "A on gpu: failed, mootai exited (1), A on cpu: compiled, kgf-finders on gpu: failed, mootai exited (1)",
         ["/s/models/kgf-finders - neural-engine,gpu,cpu", "/s/models/kgf-finders - gpu"]),
        ("d2", .finder, nil,
         [("compiling A on neural-engine\nA on neural-engine: compiled\ncompiling A on gpu\n"
            + "A on gpu: barred by an engine refusal\n", .exited(1)),
          ("", .exited(1))],
         "✓ kgf-finders: installed at /s/models/kgf-finders (weights w1); compile: A on neural-engine: compiled, A on gpu: "
            + "barred by an engine refusal, kgf-finders on cpu: failed, mootai exited (1), kgf-finders on gpu: failed, mootai exited (1)",
         ["/s/models/kgf-finders - neural-engine,gpu,cpu", "/s/models/kgf-finders - gpu"]),
        ("e", .finder, nil,
         [("A on neural-engine: compiled\nA on gpu: barred by an engine refusal\nA on cpu: compiled\n", .exited(0)),
          ("A on gpu: barred by an engine refusal\n", .exited(0)),
          ("A on gpu: compiled\n", .exited(0))],
         "✓ kgf-finders: installed at /s/models/kgf-finders (weights w1); compile: A on neural-engine: compiled, "
            + "A on gpu: barred by an engine refusal, A on cpu: compiled",
         ["/s/models/kgf-finders - neural-engine,gpu,cpu", "/s/models/kgf-finders - gpu"]),
        ("f", .judge, "/s/models/kgf-finders",
         [("J on neural-engine: compiled\nJ on gpu: barred by an engine refusal\nJ on cpu: compiled\n", .exited(0)),
          ("J on gpu: compiled\n", .exited(0))],
         "✓ kgf-judge: already installed from the same tarball; compile: J on neural-engine: compiled, J on gpu: compiled, "
            + "J on cpu: compiled",
         ["/s/models/kgf-judge /s/models/kgf-finders neural-engine,gpu,cpu",
          "/s/models/kgf-judge /s/models/kgf-finders gpu"]),
    ] as [(String, ModelsManifest.Kind, String?, [(String, ModelCompileReport.Termination)], String, [String])])
    func barredGPURerun(row: String, kind: ModelsManifest.Kind, selector: String?,
                        script: [(String, ModelCompileReport.Termination)], line: String, calls: [String]) async {
        let made = Calls()
        let installer = Self.installer(made: made, script: script)
        let outcome: ModelInstallOutcome = kind == .judge ? .unchanged(id: "kgf-judge")
            : .installed(id: "kgf-finders", directory: URL(fileURLWithPath: "/s/models/kgf-finders"), weightsID: "w1")
        let id = kind == .judge ? "kgf-judge" : "kgf-finders"
        #expect(await installer.line(after: outcome, entry: Self.entry(id: id, kind: kind),
                                     selectorDirectory: selector.map { URL(fileURLWithPath: $0, isDirectory: true) }) == line)
        #expect(await made.made == calls)
    }

    @Test("A required span encoder or pair scorer in place gets its compile report; nothing else is compiled", arguments: [
        (RequiredModels.Outcome.unchanged(id: "arctic-embed-s-w60"), true,
         "✓ arctic-embed-s-w60: already installed and verified; compile: arctic-embed-s-w60 on cpu: compiled",
         ["/s/models/arctic-embed-s-w60 - neural-engine,gpu,cpu"]),
        (.installed(id: "arctic-embed-s-w60", source: "the payload"), true,
         "✓ arctic-embed-s-w60: installed from the payload; compile: arctic-embed-s-w60 on cpu: compiled",
         ["/s/models/arctic-embed-s-w60 - neural-engine,gpu,cpu"]),
        (.installed(id: "kgf-finders", source: "the payload"), true, "✓ kgf-finders: installed from the payload", []),
        (.refused(id: "arctic-embed-s-w60", reason: "bad"), true, "✗ arctic-embed-s-w60: refused, bad", []),
        (.releaseMissing(id: "ms-marco-minilm-l6-cross-v1", tag: "v1", asset: "a.tar.gz", repository: "o/r"), true,
         "✗ ms-marco-minilm-l6-cross-v1: refused, release tag v1 (asset a.tar.gz) not found in o/r; "
            + "no other repository is tried (MOOTX01_REPO names another)", []),
        (.unchanged(id: "arctic-embed-s-w60"), false, "✓ arctic-embed-s-w60: already installed and verified", []),
    ] as [(RequiredModels.Outcome, Bool, String, [String])])
    func requiredModelLine(outcome: RequiredModels.Outcome, compiles: Bool, line: String, calls: [String]) async {
        let made = Calls()
        let compile = compiles ? Self.compile(made: made, script: [("arctic-embed-s-w60 on cpu: compiled\n", .exited(0))]) : nil
        #expect(await RequiredModels.line(after: outcome, modelsDirectory: URL(fileURLWithPath: "/s/models", isDirectory: true),
                                          compile: compile) == line)
        #expect(await made.made == calls)
    }

    @Test("A compile barred on the GPU runs once more on the GPU alone, never twice", arguments: [
        ([("A on neural-engine: compiled\nA on gpu: compiled\n", .exited(0))], nil,
         "; compile: A on neural-engine: compiled, A on gpu: compiled", ["/m/e - neural-engine,gpu,cpu"]),
        ([("A on neural-engine: compiled\nA on gpu: barred by an engine refusal\n", .exited(0)),
          ("A on gpu: compiled\n", .exited(0))], "/m/f",
         "; compile: A on neural-engine: compiled, A on gpu: compiled", ["/m/e /m/f neural-engine,gpu,cpu", "/m/e /m/f gpu"]),
        ([("A on neural-engine: compiled\nA on gpu: barred by an engine refusal\n", .exited(0)),
          ("A on gpu: barred by an engine refusal\n", .exited(0)), ("A on gpu: compiled\n", .exited(0))], nil,
         "; compile: A on neural-engine: compiled, A on gpu: barred by an engine refusal",
         ["/m/e - neural-engine,gpu,cpu", "/m/e - gpu"]),
    ] as [([(String, ModelCompileReport.Termination)], String?, String, [String])])
    func compiled(script: [(String, ModelCompileReport.Termination)], selector: String?, suffix: String,
                  calls: [String]) async {
        let made = Calls()
        let report = await ModelCompileReport.compiled(by: Self.compile(made: made, script: script),
                                                       directory: URL(fileURLWithPath: "/m/e", isDirectory: true),
                                                       selector: selector.map { URL(fileURLWithPath: $0, isDirectory: true) },
                                                       units: ModelComputeUnit.allCases)
        #expect(report.suffix == suffix)
        #expect(await made.made == calls)
    }

    actor Calls {
        var made: [String] = []
        func record(_ call: String) -> Int {
            made.append(call)
            return made.count - 1
        }
    }

    static func installer(made: Calls, script: [(String, ModelCompileReport.Termination)]) -> ModelPackageInstaller {
        var installer = ModelPackageInstaller(
            settingsDirectory: URL(fileURLWithPath: "/s", isDirectory: true), runtime: "coreai",
            validate: { _, _, _ in nil }, keys: { _, _ in [:] }, fetch: { _, _, _ in }, clearCompiledCache: { _ in })
        installer.compile = compile(made: made, script: script)
        return installer
    }

    static func compile(made: Calls, script: [(String, ModelCompileReport.Termination)]) -> ModelPackageInstaller.CompilePackage {
        { directory, selectorDirectory, units in
            let index = await made.record("\(directory.path) \(selectorDirectory?.path ?? "-") "
                + units.map(\.rawValue).joined(separator: ","))
            let (output, termination) = script[min(index, script.count - 1)]
            return ModelCompileReport(packageDirectory: directory, units: units, output: output, termination: termination)
        }
    }

    static func entry(id: String, kind: ModelsManifest.Kind) -> ModelsManifest.Entry {
        ModelsManifest.Entry(id: id, kind: kind, shape: nil, runtime: "coreai",
            url: URL(fileURLWithPath: "/t.tar.gz"), sha256: String(repeating: "0", count: 64), weightsID: "w1",
            files: [], isDefault: true)
    }
}
