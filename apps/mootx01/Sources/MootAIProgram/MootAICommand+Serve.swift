#if os(macOS) && canImport(CoreAI)
import ArgumentParser
import CorpusKitProviders
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import Synchronization

extension MootAICommand {
    /// Serve worker protocol 6 until stdin closes (the default subcommand).
    public struct Serve: AsyncParsableCommand {
        public static let configuration = CommandConfiguration(
            commandName: "serve", abstract: "Serve worker protocol 6 on stdin/stdout until stdin closes.")

        @OptionGroup var hosting: Hosting

        @Argument(parsing: .postTerminator,
                  help: "After --, the Tiny extractor's options when this process hosts the extractor.")
        var nuExtract: [String] = []

        public init() {}

        public mutating func run() async throws {
            MootAICommand.adoptEngineGuard()
            let extractor = nuExtract.isEmpty ? nil : try NuExtract.parse(nuExtract).engineConfiguration()
            try await MootAICommand.serve(host: hosting.host(extractor: extractor))
        }
    }
}
#endif
