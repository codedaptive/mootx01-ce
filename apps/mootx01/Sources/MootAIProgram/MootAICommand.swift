import ArgumentParser
import FactExtractionKitProviders
import Foundation

#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Synchronization

/// `mootai`, the model worker program (MODELRUNTIMEKIT_SPEC § The model worker
/// program): arguments, the protocol-6 pipe loop, and nothing else. The models,
/// slots, load states and placement rules are ModelRuntimeKit's `ModelHost`;
/// the kits that own the models supply its loaders and operations (extraction
/// is FactExtractionKit's `TinyExtractionOperation`, registered on the host);
/// ModelRuntimeKit's `MootAIWire` translates the frames. Every product process
/// runs its hosted models in one `mootai` child (ModelRuntimeKit's `MootAIChild`).
public struct MootAICommand: AsyncParsableCommand {
    public static let configuration = CommandConfiguration(
        commandName: "mootai",
        abstract: "MOOT's model worker: runs the models and speaks worker protocol 6 on stdin/stdout.",
        subcommands: [Serve.self, Bench.self, Compile.self],
        defaultSubcommand: Serve.self)

    public init() {}

    /// Set this process's engine compile guard (`CoreAIModelLoad.engineGuard`)
    /// to FactExtractionKit's `CorpusEngineCompileGuard`. Every process that
    /// loads Core AI sets the guard before its first load, because the guard
    /// reads its own process's log after a compile.
    static func adoptEngineGuard() {
        CoreAIModelLoad.engineGuard = CorpusEngineCompileGuard()
    }

    static func registerKitBackends(_ loaders: inout ModelHostLoaders) {
        loaders.register(FactExtractionHostRegistration.registration)
        loaders.register(LatticeClassifierRegistration.fgzRegistration)
        loaders.register(LLMLinguaHostRegistration.registration)
    }

    /// The longest the unload at the end of `serve` waits for hosted models to
    /// unload, including a load still in flight that the unload discards. The
    /// parent (ModelRuntimeKit's `MootAIChild`) stops this process after stdin EOF
    /// with a 5 s graceful exit (`MootAIProcess.gracefulExitSeconds`) before SIGKILL, so 3 s
    /// keeps the unload wait inside that window; a longer wait could be killed
    /// mid-unload. It bounds the unload wait only: `host.lanes.finish()`, which
    /// runs before it, is not bounded.
    static let unloadBound: Duration = .seconds(3)

    static func serve(host: ModelHost, input: FileHandle = .standardInput,
                      output: FileHandle = .standardOutput) async throws {
        let writer = FrameWriter(output)
        let send: @Sendable (MootAIWire.Response) async -> Void = { response in
            writer.write(await MootAIWire.decorate(response, host: host))
        }
        while let frame = try MootAIProtocol.readRequest(from: input, allowCleanEOF: true) {
            let request: MootAIWire.Request
            switch frame {
            case .request(let decoded):
                request = decoded
            case .refusedClassifierLoad(let refused):
                await send(await MootAIWire.refusedLoadAnswer(refused, host: host))
                continue
            }
            guard let unit = await MootAIWire.unit(for: request, host: host) else {
                await send(await MootAIWire.answer(request, host: host))
                continue
            }
            let accepted = host.lanes.submit(on: unit, {
                await MootAIWire.answer(request, host: host)
            }, then: send)
            if !accepted { await send(MootAIWire.noSlot(request, on: unit)) }
        }
        await host.lanes.finish()
        // The loads this abandons at the bound are dropped: their ids are not
        // reported, because the process exits next.
        _ = await host.unloadAll(within: Self.unloadBound)
    }

    /// Writes one frame at a time, from any lane.
    private final class FrameWriter: Sendable {
        private let output: Mutex<FileHandle>
        init(_ output: FileHandle) { self.output = Mutex(output) }

        /// A write that fails means the daemon has gone; the read loop then ends.
        func write(_ response: MootAIWire.Response) {
            output.withLock { try? MootAIProtocol.write(response, to: $0) }
        }
    }
}
#else
public struct MootAICommand: AsyncParsableCommand {
    public static let configuration = CommandConfiguration(
        commandName: "mootai", abstract: "MOOT's model worker; unavailable without a CoreAI-capable SDK.")

    public init() {}

    public mutating func run() async throws {
        throw ValidationError("mootai requires macOS with a CoreAI-capable SDK")
    }
}
#endif
