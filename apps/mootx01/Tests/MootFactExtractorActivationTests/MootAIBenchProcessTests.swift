#if os(macOS) && canImport(CoreAI) && canImport(MootAIProgram)
import ArgumentParser
import Foundation
import ModelRuntimeKit
import Testing
@testable import MootAIProgram

/// What `mootai bench` does as a process.
@Suite("mootai bench process")
struct MootAIBenchProcessTests {
    @Test("the stress child holds the engine, the sample counts the call graph only, classifier lines are strict")
    func theBenchProcess() throws {
        #expect(MootAIBenchProcess.stressArguments(["bench", "--kind", "encoder", "--gpu-first", "m", "--stress", "--repeat", "2"])
                == ["bench", "--kind", "encoder", "--hold", "--repeat", "2"])
        #expect(MootAIBenchProcess.stressArguments(["bench", "--gpu-first=m", "--stress"]) == ["bench", "--hold"])
        let report = """
        Analysis of sampling mootai
        Call graph:
          2 AGXMetal13_3  (in AGXMetal)
          1 H11ANEServicesThread

        Total number in stack (recursive counted multiple times):
          5 AGXMetal
        Sort by top of stack:
          9 IOGPU
        Binary Images:
          0x1 com.apple.ANEServices AppleNeuralEngine
        """
        let sample = MootAIBenchProcess.count(sampleText: report)
        #expect(sample.neuralEngineFrames == 1 && sample.gpuFrames == 1)
        let request = try MootAIBenchProcess.classification(Data(
            #"{"text":"Ada wrote","labels":[{"id":"born","text":"born in"}],"multiLabel":true,"taskRecipe":"r","limit":2}"#.utf8))
        #expect(request.labels.count == 1 && request.multiLabel && request.limit == 2)
        #expect(throws: (any Error).self) {
            _ = try MootAIBenchProcess.classification(Data(#"{"text":"t","labels":[],"taskRecipe":"r","limit":1}"#.utf8))
        }
    }

    /// The Rust test `the_stress_child_distinguishes_flag_positions_from_values`
    /// (`apps/mootx01/rust/src/bin/mootai.rs`) shares these vectors (R-218 item 3,
    /// S2). Rust's `--parent 4242` is left out: Rust adds `--parent` only on Windows,
    /// and Swift never adds it (R-208). Vector 1 spells its `--` model as
    /// `--model=--`, so the argv it forwards also parses; the parse is checked below.
    /// Vector 6 is shared: `--gpu-first=x` in a value position is the model's value
    /// and is kept, and `--gpu-first=y` in a flag position is dropped alone.
    @Test("the stress child distinguishes flag positions from values")
    func theStressChildDistinguishesFlagPositionsFromValues() throws {
        let prefix = ["bench", "--kind", "extractor", "--inputs", "/i"]
        let vector1 = prefix + ["--model=--", "--stress", "--", "--gguf", "/m"]
        let forwarded = MootAIBenchProcess.stressArguments(vector1)
        #expect(forwarded == prefix + ["--model=--", "--hold", "--", "--gguf", "/m"], "vector 1")
        // The forwarded argv parses: the model is `--`, the child holds, and the Tiny's options follow `--`.
        let child = try MootAICommand.Bench.parse(Array(forwarded.dropFirst()))
        #expect(child.model == "--" && child.hold && child.nuExtract == ["--gguf", "/m"],
                "vector 1: the forwarded argv parses to model --, hold, nuextract --gguf /m")
        #expect(MootAIBenchProcess.stressArguments(prefix + ["--model", "--stress", "--stress"])
                == prefix + ["--model", "--stress", "--hold"], "vector 2")
        #expect(MootAIBenchProcess.stressArguments(prefix + ["--model", "--gpu-first", "--stress"])
                == prefix + ["--model", "--gpu-first", "--hold"], "vector 3")
        #expect(MootAIBenchProcess.stressArguments(prefix + ["--gpu-first", "--", "--stress"])
                == prefix + ["--hold"], "vector 4")
        let unchanged = prefix + ["--hold", "--", "--stress", "--gpu-first", "worker", "--hold"]
        #expect(MootAIBenchProcess.stressArguments(unchanged) == unchanged, "vector 5")
        #expect(MootAIBenchProcess.stressArguments(prefix + ["--model", "--gpu-first=x", "--gpu-first=y", "--stress"])
                == prefix + ["--model", "--gpu-first=x", "--hold"], "vector 6")
    }

    /// The Rust twin shares these parser-valid vectors, including empty attached
    /// values. The literal rewrite vectors above also cover parser-invalid inputs.
    @Test("the stress rewrite parses as the hold of the same bench", arguments: [
        "--model=--stress --stress",
        "--model=--gpu-first --stress",
        "--gpu-first=-- --stress",
        "--stress --hold -- --stress --gpu-first worker --hold",
        "--model=--gpu-first=x --gpu-first=y --stress",
        "--model=-- --stress -- --gguf /m",
        "--stress=",
        "--model= /m --stress",
        "--gpu-first= g --stress",
        "--model= /m --gpu-first g --stress",
        "--stress --gpu-first=g",
    ])
    func theStressRewriteParsesAsTheHoldOfTheSameBench(_ flags: String) throws {
        let argv = ["bench", "--kind", "extractor", "--inputs", "/i"] + flags.split(separator: " ").map(String.init)
        let original = try MootAICommand.Bench.parse(Array(argv.dropFirst()))
        #expect(original.stress, "\(flags)")
        let rewritten = MootAIBenchProcess.stressArguments(argv)
        let child = try MootAICommand.Bench.parse(Array(rewritten.dropFirst()))
        #expect(child.hold, "\(flags)")
        #expect(!child.stress, "\(flags)")
        #expect(child.gpuFirst.isEmpty, "\(flags)")
        #expect(child.model == original.model, "\(flags)")
        #expect(child.kind == original.kind, "\(flags)")
        #expect(child.inputs == original.inputs, "\(flags)")
        #expect(child.repeats == original.repeats, "\(flags)")
        #expect(child.nuExtract == original.nuExtract, "\(flags)")
    }

    /// The usage exit (64) a refused parse exits with, or nil when the parse is accepted.
    private func usageExit<T: ParsableCommand>(_ type: T.Type, _ args: [String]) -> Int32? {
        do {
            _ = try T.parse(args)
            return nil
        } catch {
            return T.exitCode(for: error).rawValue
        }
    }

    /// The Swift side of the R-218 twin of the same name (R-14, R-218 item 4): the
    /// `=` form and the separate form of one value option give the same value, for
    /// `bench` and for `serve`.
    @Test("the = form and the separate form give the same value")
    func theMootaiEqualsFormAndTheSeparateFormGiveTheSameValue() throws {
        let equals = try MootAICommand.Bench.parse(["--kind=encoder", "--inputs=/i", "--model=/m", "--repeat=2", "--gpu-first=a"])
        let separate = try MootAICommand.Bench.parse(["--kind", "encoder", "--inputs", "/i", "--model", "/m", "--repeat", "2", "--gpu-first", "a"])
        #expect(equals.kind == "encoder" && separate.kind == "encoder", "bench --kind")
        #expect(equals.inputs == "/i" && separate.inputs == "/i", "bench --inputs")
        #expect(equals.model == "/m" && separate.model == "/m", "bench --model")
        #expect(equals.repeats == 2 && separate.repeats == 2, "bench --repeat")
        #expect(equals.gpuFirst == ["a"] && separate.gpuFirst == ["a"], "bench --gpu-first")
        let serveEquals = try MootAICommand.Serve.parse(["--span-encoder=/e", "--pair-scorer=/s", "--gpu-first=m"])
        let serveSeparate = try MootAICommand.Serve.parse(["--span-encoder", "/e", "--pair-scorer", "/s", "--gpu-first", "m"])
        #expect(serveEquals.hosting.spanEncoder == "/e" && serveSeparate.hosting.spanEncoder == "/e", "serve --span-encoder")
        #expect(serveEquals.hosting.pairScorer == "/s" && serveSeparate.hosting.pairScorer == "/s", "serve --pair-scorer")
        #expect(serveEquals.hosting.gpuFirst == ["m"] && serveSeparate.hosting.gpuFirst == ["m"], "serve --gpu-first")
    }

    /// The Swift side of the R-218 twin of the same name: a separate dash-leading
    /// value is refused with the usage exit, and the `=` form takes it.
    @Test("a dash-leading separate mootai value is refused")
    func aDashLeadingSeparateMootaiValueIsRefused() throws {
        let base = ["--kind", "encoder", "--inputs", "/i"]
        #expect(usageExit(MootAICommand.Bench.self, base + ["--model", "-x"]) == 64, "bench --model -x")
        #expect(usageExit(MootAICommand.Bench.self, base + ["--model", "--"]) == 64, "bench --model --")
        #expect(usageExit(MootAICommand.Serve.self, ["--span-encoder", "-x"]) == 64, "serve --span-encoder -x")
        #expect(try MootAICommand.Bench.parse(base + ["--model=-x"]).model == "-x", "bench --model=-x")
        #expect(try MootAICommand.Serve.parse(["--span-encoder=-x"]).hosting.spanEncoder == "-x", "serve --span-encoder=-x")
    }

    /// The Swift side of the R-218 twin of the same name: `--name=` reads as the
    /// bare option, and a separate empty token and a lone dash are values.
    @Test("an empty mootai = reads as the bare option")
    func anEmptyMootaiEqualsReadsAsTheBareOption() throws {
        let base = ["--kind", "encoder", "--inputs", "/i"]
        #expect(try MootAICommand.Bench.parse(base + ["--model=", "/m"]).model == "/m", "bench --model= /m")
        #expect(usageExit(MootAICommand.Bench.self, base + ["--model="]) == 64, "bench --model= at the end")
        #expect(try MootAICommand.Bench.parse(base + ["--model", ""]).model == "", "bench --model \"\"")
        #expect(try MootAICommand.Bench.parse(base + ["--model", "-"]).model == "-", "bench --model -")
    }

    /// The Swift side of the R-218 twin of the same name: a mootai flag takes no
    /// value, so `--stress=` reads as the bare flag and an attached value is refused.
    @Test("a mootai flag refuses an attached value")
    func aMootaiFlagRefusesAnAttachedValue() throws {
        let base = ["--kind", "encoder", "--inputs", "/i"]
        #expect(try MootAICommand.Bench.parse(base + ["--stress="]).stress == true, "bench --stress=")
        #expect(usageExit(MootAICommand.Bench.self, base + ["--stress=x"]) == 64, "bench --stress=x")
        #expect(try MootAICommand.Bench.parse(base + ["--hold="]).hold == true, "bench --hold=")
        #expect(usageExit(MootAICommand.Bench.self, base + ["--hold=x"]) == 64, "bench --hold=x")
    }

    @Test("classifier descriptor refusal produces a report", arguments: [
        (0, "324d3cbb7cf9ea90a09955d69ad213258a7688a65d195f36174ca51604dfd5d5"),
        (-1, "178d02534231fe22a1aa390059d6433d8ba996fcc30b3d05b5e5d8f08d4985da"),
    ])
    func classifierDescriptorRefusal(inputLimit: Int, packageID: String) async throws {
        let descriptor = ModelPackageDescriptor(
            packageID: "", checkpointRevision: "r", assets: [], tokenizerHash: "",
            architecture: "arch", precision: "fp16", backendABI: "abi", adapterVersion: "a",
            supportedTaskKinds: ["classify"], languages: ["en"], inputLimit: inputLimit,
            outputLimit: 0, installedBytes: 0, estimatedPeakBytes: 1)
        #expect(try descriptor.derivedPackageID() == packageID)
        let json = #"""
        {"packageID":"\#(packageID)","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["classify"],"languages":["en"],"inputLimit":\#(inputLimit),"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}
        """#
        let bench = try MootAICommand.Bench.parse(["--kind", "classifier", "--inputs", "/unused"])
        let parsed = try MootAICommand.Bench.classifierInputs(
            descriptor: Data(json.utf8),
            lines: [#"{"text":"Ada wrote","labels":[{"id":"born","text":"born in"}],"multiLabel":true,"taskRecipe":"r","limit":2}"#])
        let report = await bench.workload(host: try bench.makeHost(), parsed: parsed, repeats: 1,
                                          now: { ContinuousClock.now }, minimumSeconds: 0, afterLoad: {})
        #expect(report.kind == "classifier")
        #expect(report.inputs == 1)
        #expect(report.firstFailure == "unsupportedPackage")
        #expect(report.loadSeconds == nil)
        #expect(report.items == 0)
    }

    @Test("serve --start-unit takes gpu or cpu and refuses any other unit")
    func serveStartUnitTakesGpuOrCpu() throws {
        let accepted: [(args: [String], unit: ModelComputeUnit?, label: String)] = [
            (["--start-unit", "gpu"], .gpu, "--start-unit gpu"),
            (["--start-unit=cpu"], .cpu, "--start-unit=cpu"),
            ([], nil, "absent"),
        ]
        for row in accepted {
            #expect(try MootAICommand.Serve.parse(row.args).hosting.startComputeUnit == row.unit, "\(row.label)")
        }
        let refused: [(args: [String], label: String)] = [
            (["--start-unit", "neural-engine"], "--start-unit neural-engine"),
            (["--start-unit", "bogus"], "--start-unit bogus"),
        ]
        for row in refused {
            #expect(usageExit(MootAICommand.Serve.self, row.args) == 64, "\(row.label)")
        }
    }
}
#endif
