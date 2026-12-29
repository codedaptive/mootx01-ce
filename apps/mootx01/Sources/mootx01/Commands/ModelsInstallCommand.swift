// ModelsInstallCommand.swift
//
// `mootx01 models install <id> | --defaults`.

import ArgumentParser
import CorpusKitProviders
import FactExtractionKit
import Foundation
import GeniusLocusKit
import MootEstateOpen
import MootFactExtractorActivation
import MootProductIdentity

struct ModelsInstallCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "install",
        abstract: "Install one model package, or every default one.",
        discussion: """
        Each package is fetched, checked against the manifest's sha256 and per-file pins, validated
        as activation validates it, and placed at <settingsDir>/models/<id>/; then its
        fact_extraction key is written. A package already installed from the same tarball is left as it is.
        """
    )

    @Argument(help: "The package id to install.")
    var id: String?

    @Flag(name: .customLong("defaults"), help: "Install every package the manifest marks default.")
    var defaults = false

    @Option(name: .customLong("manifest"), help: "The models manifest: a path, or a file or https URL.")
    var manifest: String?

    @Option(name: .customLong("db"), help: "The estate whose settings receive the packages.")
    var db: String?

    func validate() throws {
        guard (id == nil) != (defaults == false) else {
            throw ValidationError("'models install' takes one package id, or --defaults.")
        }
    }

    func run() async throws {
        try await run(errorLine: { line in
            Mootx01Output.standardError(line + "\n") { FileHandle.standardError.write(Data((line + "\n").utf8)); return true }
        })
    }

    func run(errorLine: (String) -> Void) async throws {
        func refuse(_ reason: String) -> ExitCode {
            errorLine("mootx01 models install: \(reason)")
            return ExitCode.failure
        }
        let estate: EstateRecord
        do { estate = try EstateOpen.catalog(selecting: db).active }
        catch { throw refuse("\(error)") }
        let settingsDirectory = estate.kind == .registered ? EstateCatalog.configurationDirectory : estate.directory
        guard let executable = ModelsCommand.executableURL() else {
            throw refuse("could not resolve the mootx01 executable")
        }
        let location = manifest ?? ModelsManifest.defaultURL(executableURL: executable).path
        let models: ModelsManifest
        do { models = try await ModelsManifest.load(location) }
        catch { throw refuse("\(error)") }
        let installer = ModelsCommand.installer(settingsDirectory: settingsDirectory,
            compile: MootAICompileRun.package(executableURL: executable,
                coreAIPrecision: MootProductIdentity.Settings.load(
                    configurationDirectory: settingsDirectory).factExtractionCoreAIPrecision))
        let outcomes: [ModelInstallOutcome]
        let entries: [ModelsManifest.Entry]
        if let id {
            guard let entry = models.packages.first(where: { $0.id == id }) else {
                throw refuse("the models manifest names no package \(id)")
            }
            let outcome = await installer.install(entry)
            if case .skipped(let skipped, let reason) = outcome { outcomes = [.refused(id: skipped, reason: reason)] }
            else { outcomes = [outcome] }
            entries = [entry]
        } else {
            outcomes = await installer.installDefaults(models)
            entries = ModelPackageInstaller.defaultEntries(models)
        }
        for (outcome, entry) in zip(outcomes, entries) {
            print(await installer.line(after: outcome, entry: entry, selectorDirectory: nil))
        }
        guard outcomes.allSatisfy(\.succeeded) else { throw ExitCode.failure }
    }
}
