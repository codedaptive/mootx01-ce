import Foundation
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

enum MootAICompileRun {
    static func package(executableURL: URL, coreAIPrecision: String?) -> ModelPackageInstaller.CompilePackage {
        let mootai = MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: executableURL)
        return { directory, selectorDirectory, units in
            await withCheckedContinuation { continuation in
                DispatchQueue.global().async {
                    continuation.resume(returning: run(mootai: mootai, directory: directory, selectorDirectory: selectorDirectory,
                                                       units: units, coreAIPrecision: coreAIPrecision))
                }
            }
        }
    }

    private static func run(mootai: URL, directory: URL, selectorDirectory: URL?, units: [ModelComputeUnit],
                            coreAIPrecision: String?) -> ModelCompileReport {
        let process = Process()
        process.executableURL = mootai
        process.arguments = ["compile", directory.path]
            + (units == ModelComputeUnit.allCases ? [] : units.flatMap { ["--unit", $0.rawValue] })
            + (selectorDirectory.map { ["--selector", $0.path] } ?? [])
            + (coreAIPrecision.map { ["--coreai-precision", $0] } ?? [])
        let stdout = Pipe()
        process.standardOutput = stdout
        let report = { (output: String, termination: ModelCompileReport.Termination) in
            ModelCompileReport(packageDirectory: directory, units: units, output: output,
                               termination: termination)
        }
        do { try process.run() } catch { return report("", .launchFailed(error.localizedDescription)) }
        let output = drain(stdout.fileHandleForReading)
        process.waitUntilExitByPolling()
        return report(output, process.terminationReason == .uncaughtSignal
            ? .signal(process.terminationStatus) : .exited(process.terminationStatus))
    }

    private static func drain(_ handle: FileHandle) -> String {
        var output = Data()
        var pending = Data()
        while true {
            let chunk = handle.availableData
            guard !chunk.isEmpty else { break }
            output.append(chunk)
            pending.append(chunk)
            while let newline = pending.firstIndex(of: UInt8(ascii: "\n")) {
                let line = String(decoding: pending[pending.startIndex..<newline], as: UTF8.self)
                pending.removeSubrange(pending.startIndex...newline)
                if line.hasPrefix("compiling ") {
                    print(line)
                    fflush(stdout)
                }
            }
        }
        return String(decoding: output, as: UTF8.self)
    }
}
