import AriaMCP
import ArgumentParser
import CorpusKit
import CorpusKitProviders
import FactExtractionKit
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import LocusKitSchemaMigrations
import MootInstallerCore
import MootEstateOpen
import MootFactExtractorActivation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
import SynapseKit
import VaultKit

struct UpgradeCommand: AsyncParsableCommand {
    /// The schema step's refusal of a schema this build neither upgrades nor serves: the
    /// text after `✗ schema upgrade ` on stdout and after `failed: ` in the typed failure,
    /// the Rust port's `StepRefusal::UnsupportedSchema` Display byte for byte. It carries
    /// its own advice, so no retry advice follows it.
    static func unsupportedSchemaRefusal(found: Int) -> String {
        "refused: this estate is at LocusKit schema \(found).\n"
            + "    This build upgrades schema \(LocusKitSchema.supportedUpgradeFloor) (CE 1.0.35/1.0.37) and serves schema "
            + "\(LocusKitSchema.version); nothing was changed.\n"
            + "    A pre-release development estate at 11–18 is moved to a supported version by the schema surgery "
            + "script, not by this build; a newer estate needs a newer build."
    }

    static let estateOnlyOrder: [EstateStep] = [
        .schema, .matrixRecords, .retireLegacyEncryptionOptOut, .refreshManifest,
        .pgStorageLayout, .preferenceTableMigration,
        .vaultClassBackfill, .factSourceRegradeRepair,
        .searchProjectionBackfill, .wholeRecordVacuum, .sharedContentReclaim,
        .recallTimeConvergence, .sscFactsBackfill, .densePoolingConvergence,
        .spanEncodeBackfill, .vectorReclaim, .derivationQualityRankBackfill,
        .canonicalPayloadConvergence, .modelPackagesInstall, .templateFactReprojection,
    ]
    static let alreadyCurrentOrder = estateOnlyOrder
    static let convergeOrder: [EstateStep] = [
        .schema, .matrixRecords, .retireLegacyEncryptionOptOut, .refreshManifest,
        .pgStorageLayout, .preferenceTableMigration, .vaultClassBackfill,
        .factSourceRegradeRepair, .sscFactsBackfill, .searchProjectionBackfill,
        .wholeRecordVacuum, .sharedContentReclaim, .recallTimeConvergence,
        .densePoolingConvergence, .spanEncodeBackfill, .vectorReclaim,
        .derivationQualityRankBackfill, .canonicalPayloadConvergence,
        .modelPackagesInstall, .templateFactReprojection,
    ]

    static func runEstateSteps(_ order: [EstateStep],
                               perform: (EstateStep) async throws -> Void) async throws {
        for step in order {
            do { try await perform(step) }
            catch let existing as UpgradeFailure { throw existing }
            catch let refusal as StepRefusal { throw UpgradeFailure.estateStep(step, cause: .refused(refusal)) }
            catch { throw UpgradeFailure.estateStep(step, cause: .thrown(error)) }
        }
    }

    static func runInstallEstatePhase(
        route: EstateRoute, options: InstallConvergence.Options, steps: InstallConvergence.Steps,
        residentServes: Bool, finding: ResidentFinding? = nil,
        daemon: EstateEncryptionMigrator.DaemonControl,
        beforeEstate: () -> Void = {}, afterEstate: () -> Void = {},
        statsStore: () async -> Bool = { true },
        perform: (EstateStep) async throws -> Void
    ) async throws {
        var failure: (any Error)?
        await InstallConvergence.run(options, steps: steps) {
            beforeEstate()
            let statsUpgraded = await statsStore()
            do {
                try await runEstatePhase(route: route, residentServes: residentServes,
                                         finding: finding, daemon: daemon, perform: perform)
                afterEstate()
                if !statsUpgraded { failure = ExitCode.failure }
                return true
            } catch {
                failure = error
                return false
            }
        }
        if let failure { throw failure }
    }

    func performEstateStep(
        _ step: EstateStep, route: EstateRoute, estate: EstateRecord, home: URL,
        provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?,
        now: Date
    ) async throws {
        let admission = mintSchemaUpgradeAdmission()
        switch step {
        case .schema: try await runSchemaUpgrade(estate: estate, home: home, admission: admission, now: now)
        case .matrixRecords: try await runMatrixRecordsUpgrade(estate: estate, home: home, admission: admission, now: now)
        case .retireLegacyEncryptionOptOut: try Self.retireLegacyEncryptionOptOut(estate: estate, admission: admission, now: now)
        case .refreshManifest: try refreshManifest(estate: estate, provideKey: provideKey, admission: admission, now: now)
        case .pgStorageLayout: try await runPGStorageLayout(estate: estate, home: home, admission: admission)
        case .preferenceTableMigration: try await runPreferenceTableMigration(estate: estate, home: home, admission: admission, now: now)
        case .vaultClassBackfill: try await runVaultClassBackfill(estate: estate, home: home)
        case .factSourceRegradeRepair: try await runFactSourceRegradeRepair(estate: estate, home: home, admission: admission, now: now)
        case .searchProjectionBackfill: try await runSearchProjectionBackfill(estate: estate, home: home, now: now)
        case .wholeRecordVacuum: try await runWholeRecordVacuum(estate: estate, home: home, now: now)
        case .sharedContentReclaim: try await runSharedContentReclaimIfPending(estate: estate, home: home, admission: admission, now: now)
        case .recallTimeConvergence: try await runRecallTimeConvergence(estate: estate, home: home, admission: admission, now: now)
        case .sscFactsBackfill: try await runSSCFactsBackfill(estate: estate, home: home, now: now)
        case .densePoolingConvergence: try await runDensePoolingConvergence(estate: estate, home: home, now: now)
        case .spanEncodeBackfill: try await runSpanEncodeBackfill(estate: estate, home: home, now: now)
        case .vectorReclaim: try await runVectorReclaim(estate: estate, home: home, now: now)
        case .derivationQualityRankBackfill: try await runDerivationQualityRankBackfill(estate: estate, home: home, admission: admission, now: now)
        case .canonicalPayloadConvergence: try await runCanonicalPayloadConvergence(estate: estate, home: home, admission: admission, now: now)
        case .modelPackagesInstall:
            let installed = await runModelPackagesInstall(estate: estate)
            if route == .estateOnly && !installed { throw StepRefusal.modelPackagesUnavailable }
        case .templateFactReprojection: try await runTemplateFactReprojection(estate: estate, home: home, admission: admission, now: now)
        case .estateQuiesce, .childConvergence, .flatLayoutAdoption:
            preconditionFailure("orchestration boundary is not an estate conversion function")
        }
    }

    static let configuration = CommandConfiguration(
        commandName: "upgrade",
        abstract: "Upgrade mootx01 to the latest release (or from a local build).",
        discussion: """
            Without flags, upgrade downloads the latest release (SHA-256
            verified, with checksums.txt authenticated by minisign before
            anything is installed or executed), installs it, and runs the
            install routine `mootx01 install` runs: config defaults, the
            required model packages (the Arctic span encoder, fetched and
            verified when absent or changed), plugin packages and
            tool permissions, then the estate migration steps and a restart of
            the background services.

            Use --from to install a local build instead of downloading:
              mootx01 upgrade --from .build/release/mootx01

            Use --check to print the latest available version without downloading:
              mootx01 upgrade --check

            Use --backfill-only to run only the estate migration steps
            (schema 10 → 19 → 20 → 21 → 22 → 23 → 24 → 25, PostgreSQL storage layout, preference table migration, vault-class backfill, fact source re-grade repair, projection backfill, whole-record vacuum,
            shared-content reclaim, recall time convergence, ssc facts, dense pooling convergence, span encode, vector reclaim,
            derivation quality rank backfill, canonical payload convergence, model package install,
            template fact re-projection) against the estate --db selects (the active estate when absent),
            then exit. No binary download, no install routine (no required-model fetch, no plugin
            convergence, no restart), no encryption offer; the model package step fetches only what the
            models manifest shipped beside the binary names. Each estate step quiesces and restores the daemon itself when the estate is the
            resident one, and leaves it running otherwise:
              mootx01 upgrade --backfill-only
            """
    )

    @Option(name: .long, help: "Path to the new binary to install (skips online check).")
    var from: String?

    /// Install a specific release tag instead of the newest stable.
    ///
    /// Load-bearing for candidate builds: `latestTag` queries GitHub's
    /// `/releases/latest`, which EXCLUDES prereleases by definition, so plain
    /// `mootx01 upgrade` can never install a `X.Y.Z-beta-NN` build — it
    /// silently installs the newest stable instead.
    ///
    /// Same name and semantics as `MOOTX01_VERSION` in install.sh / install.ps1,
    /// and the exact string every candidate release note already prints. The
    /// download path takes the tag verbatim: `download(tag:)` builds the asset
    /// name and URL from it.
    @Option(
        name: .long,
        help: "Install this exact release tag (e.g. 1.1.0-beta-08) instead of the newest stable. Also settable via MOOTX01_VERSION.")
    var version: String?

    @Option(name: .long, help: "Estate to upgrade: a registered name, or <dir>/<name> for a transient estate. Default: the active estate. A transient estate gets the estate migration steps only.")
    var db: String?

    @Flag(name: .customLong("check"), help: "Print the latest available version and exit without downloading.")
    var checkOnly: Bool = false

    @Flag(name: .long, help: "Skip the download confirmation prompt.")
    var yes: Bool = false

    /// A daemon left running keeps its old binary, but the `mootai` child it
    /// launches next is the new one on disk (`MootAIChild`). When the two
    /// speak different protocol versions the child is ended
    /// (`malformedResponse`), so fact extraction fails until the daemon is
    /// restarted.
    @Flag(name: .long, help: "Copy the binary but skip restarting the background agents (a running daemon launches the new mootai as its model child; if their protocols differ the child is ended and fact extraction fails until the daemon restarts).")
    var noRestart: Bool = false

    @Flag(
        name: .customLong("backfill-only"),
        help: "Run only the estate migration steps (schema 10 → 19 → 20 → 21 → 22 → 23 → 24 → 25, PostgreSQL storage layout, preference table migration, vault-class backfill, fact source re-grade repair, projection backfill, whole-record vacuum, shared-content reclaim, recall time convergence, ssc facts, dense pooling convergence, span encode, vector reclaim, derivation quality rank backfill, canonical payload convergence, model package install, template fact re-projection) then exit. No binary download, no install routine (no required-model fetch, no plugin convergence, no restart), no encryption offer; the model package step fetches only what the models manifest shipped beside the binary names. Each estate step quiesces and restores the daemon itself when the estate is the resident one. Exits non-zero if any step fails; a refused schema version stops the sequence before any other step runs, and a failed plaintext declaration repair stops it before any later step runs.")
    var backfillOnly = false

    /// Internal: run ONLY the post-install convergence steps, skipping the
    /// download and the binary placement.
    ///
    /// `mootx01 upgrade` re-executes the binary it just installed with this flag,
    /// so the convergence steps run the NEW code. Without it they would run in the
    /// already-running image, which is the version being replaced.
    ///
    /// Hidden because it is not an operator-facing mode: running it by hand
    /// converges against whatever binary is currently installed, which the plain
    /// `mootx01 upgrade` no-op path already does.
    @Flag(name: .customLong("converge-only"), help: .hidden)
    var convergeOnly: Bool = false

    // The execution body stays inline: --check terminates early, then the remote
    // or local-build path places the selected binary and restarts services.
    // Extracting single-use helpers would scatter closely-related
    // error-handling logic without reducing actual complexity.
    /// Execute the upgrade sequence with the supplied registered-estate key custody.
    func run(provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?) async throws {
        let now = Date()
        let home = Self.homeDirectoryOverride ?? FileManager.default.homeDirectoryForCurrentUser
        let cwd  = URL(fileURLWithPath: FileManager.default.currentDirectoryPath)

        try await Self.runPreCatalogEstateSteps(home: home, now: now)
        let estate: EstateRecord
        do {
            estate = try EstateOpen.catalog(selecting: db).active
        } catch {
            print("mootx01 upgrade: \(error)")
            throw error
        }
        let estateOnly = !Self.runsInstallRoutine(backfillOnly: backfillOnly, transient: estate.kind == .transient)
        let downloader = Self.releaseDownloaderOverride ?? ReleaseDownloader(
            repo: Self.repoSlug(),
            currentVersion: Mootx01.currentVersion)

        // --converge-only: we ARE the freshly installed binary, re-executed by the
        // upgrade that placed us. Run the convergence steps and nothing else.
        // The parent names the directory it extracted the release archive into
        // (`RequiredModels.payloadDirectoryEnvironmentKey`), so the required
        // models come from the archive rather than a second download. A
        // transient estate takes the estate-only branch below even here. When
        // the parent holds the agents (`UpgradeAgentsHold.childEnvironmentKey`
        // is "1"), every step's resident check says the upgrade holds the
        // daemon rather than that it was not stopped.
        if convergeOnly && !estateOnly {
            let environment = ProcessInfo.processInfo.environment
            let payload = environment[RequiredModels.payloadDirectoryEnvironmentKey]
                .flatMap { $0.isEmpty ? nil : URL(fileURLWithPath: $0, isDirectory: true) }
            try await ResidentDaemonQuiesce.$agentsHeldByUpgrade.withValue(
                Self.agentsHeldByParent(environment: environment)
            ) {
                try await runConvergence(
                    estate: estate, home: home,
                    binaryPath: MootPaths.installedBinaryURL(homeDirectory: home).path,
                    payloadDirectories: payload.map(RequiredModels.payloadModelsDirectories(payloadDirectory:)) ?? [],
                    provideKey: provideKey, now: now)
            }
            return
        }

        if estateOnly {
            if estate.kind == .transient, !backfillOnly {
                print("Transient estate '\(estate.name)' at \(estate.directory.path): running the estate migration steps only.")
            }
            try await Self.runEstatePhase(
                route: .estateOnly,
                residentServes: ResidentDaemonQuiesce.residentServes(pidURL: estate.pidURL),
                finding: ResidentFinding.read(pidURL: estate.pidURL),
                daemon: .launchd(homeDirectory: home)
            ) { step in
                try await performEstateStep(step, route: .estateOnly, estate: estate, home: home, provideKey: provideKey, now: now)
            }
            return
        }

        // --check: query GitHub and print the latest tag without downloading.
        // Query-only by contract, so the encryption offer does not run here.
        if checkOnly {
            if let tag = try await downloader.latestTag() {
                print("New version available: \(tag) (current: \(Mootx01.currentVersion))")
            } else if let remote = try await downloader.latestTagIgnoringOrder() {
                // latestTag returns nil for BOTH "you are current" and "the
                // newest release is older than what you run"; this branch tells the two apart.
                let current = Mootx01.currentVersion
                if remote == current || remote == "v\(current)" {
                    print("Already up to date (\(current)).")
                } else {
                    print("""
                        Running \(current); newest published release is \(remote).
                        Nothing to upgrade to — you are ahead of the release feed. \
                        Prereleases are not listed here; install one explicitly with \
                        `mootx01 upgrade --version <tag>`.
                        """)
                }
            } else {
                print("Already up to date (\(Mootx01.currentVersion)).")
            }
            return
        }

        // Source resolution: --from is the local developer path (an explicit
        // operator choice, exempt from the release-signature gate); the default is
        // the verified remote download (ReleaseDownloader's SHA-256 + minisign
        // authentication of checksums.txt on every platform, plus tarball member
        // validation, all gating inside download itself).
        let sourcePath: String
        var downloadTmpDir: URL?
        let isRemoteDownload: Bool
        if from != nil {
            sourcePath = try resolveSource(cwd: cwd)
            isRemoteDownload = false
        } else if let pinned = version ?? ProcessInfo.processInfo.environment["MOOTX01_VERSION"],
                  !pinned.trimmingCharacters(in: .whitespaces).isEmpty {
            // Pinned tag: skip release-feed resolution entirely. This is the
            // only path that can reach a prerelease, because /releases/latest
            // never lists one.
            let tag = pinned.trimmingCharacters(in: .whitespaces)
            print("Installing pinned release \(tag) (current: \(Mootx01.currentVersion)).")
            // A pin is also a downgrade vector, so confirm when the target is
            // not newer than what is installed. --yes still skips it, matching
            // the ordinary download gate.
            if !yes, !ReleaseDownloader.isVersion(
                tag.hasPrefix("v") ? String(tag.dropFirst()) : tag,
                newerThan: Mootx01.currentVersion) {
                print("""
                    \(tag) is not newer than the installed \(Mootx01.currentVersion) — \
                    this will REPLACE your binary with an older or equal build.
                    """)
                print("Install \(tag) anyway? Type 'yes' to confirm: ", terminator: "")
                guard readLine()?.trimmingCharacters(in: .whitespaces) == "yes" else {
                    print("Aborted.")
                    throw ExitCode.failure
                }
            } else if !yes {
                print("Download and install \(tag)? Type 'yes' to confirm: ", terminator: "")
                guard readLine()?.trimmingCharacters(in: .whitespaces) == "yes" else {
                    print("Aborted.")
                    throw ExitCode.failure
                }
            }
            let binaryURL: URL
            do {
                binaryURL = try await downloader.download(tag: tag)
            } catch {
                // Candidate tags are pruned to the last few by the release
                // pipeline, so a documented beta tag goes 404 after a handful
                // of pushes. Say that, rather than emitting a bare failure.
                print("""
                    Could not download \(tag): \(error)
                    If this is a candidate build, it may have been pruned from the \
                    release feed — candidates are kept only for the most recent few. \
                    Check the available tags on the releases page.
                    """)
                throw ExitCode.failure
            }
            downloadTmpDir = binaryURL.deletingLastPathComponent()
            sourcePath = binaryURL.path
            isRemoteDownload = true
        } else {
            let tag: String?
            do {
                tag = try await downloader.latestTag()
            } catch {
                print("""
                    Cannot reach the release feed (\(error)).
                    For a local build use `mootx01 upgrade --from <path>`.
                    """)
                throw ExitCode.failure
            }
            guard let tag else {
                print("Already up to date (\(Mootx01.currentVersion)).")
                func convergeCurrent(agentsHeld: Bool) async throws {
                    var options = Self.installOptions(noRestart: noRestart)
                    if agentsHeld { options.restartAgents = false }
                    try await ResidentDaemonQuiesce.$agentsHeldByUpgrade.withValue(agentsHeld) {
                        try await Self.runInstallEstatePhase(
                            route: .alreadyCurrent, options: options,
                            steps: Self.installSteps(home: home, binaryURL: MootPaths.installedBinaryURL(homeDirectory: home),
                                                     payloadDirectories: ModelsCommand.executableURL()
                                                         .map(RequiredModels.payloadModelsDirectories(besideBinary:)) ?? []),
                            residentServes: ResidentDaemonQuiesce.residentServes(pidURL: estate.pidURL),
                            finding: ResidentFinding.read(pidURL: estate.pidURL),
                            daemon: .launchd(homeDirectory: home),
                            afterEstate: { convergeDaemonBundle(home: home) },
                            statsStore: { await Self.upgradeStatsStoreStep() }
                        ) { step in
                            try await performEstateStep(step, route: .alreadyCurrent, estate: estate, home: home, provideKey: provideKey, now: now)
                        }
                    }
                }
                #if os(macOS)
                if let hold = Self.upgradeAgentsHold(noRestart: noRestart, home: home) {
                    try await hold.around { try await convergeCurrent(agentsHeld: true) }
                } else {
                    try await convergeCurrent(agentsHeld: false)
                }
                #else
                try await convergeCurrent(agentsHeld: false)
                #endif
                offerEstateEncryptionIfNeeded(estate: estate, home: home, now: now)
                return
            }
            print("New version available: \(tag) (current: \(Mootx01.currentVersion))")

            // Typed confirmation before replacing the installed binary,
            // skipped by --yes. A non-TTY
            // caller without --yes reads EOF and aborts, never blocks.
            if !yes {
                print("Download and install \(tag)? Type 'yes' to confirm: ", terminator: "")
                guard readLine()?.trimmingCharacters(in: .whitespaces) == "yes" else {
                    print("Aborted.")
                    throw ExitCode.failure
                }
            }
            let binaryURL = try await downloader.download(tag: tag)
            // The tarball unpacks moot-mgr beside mootx01 in the same temp
            // directory, so the existing mgr-sibling pickup below applies to
            // the remote path unchanged.
            downloadTmpDir = binaryURL.deletingLastPathComponent()
            sourcePath = binaryURL.path
            isRemoteDownload = true
        }
        defer {
            if let downloadTmpDir {
                try? FileManager.default.removeItem(at: downloadTmpDir)
            }
        }
        print("Upgrading from: \(sourcePath)")

        // The convergence in this image, for `placeAndConverge` to run only
        // when the placed binary cannot launch; inside the agent hold its
        // resident checks say the upgrade holds the daemon.
        func convergeInImage(binaryPath: String, payloadDirectory: URL, agentsHeld: Bool) async throws {
            try await ResidentDaemonQuiesce.$agentsHeldByUpgrade.withValue(agentsHeld) {
                try await runConvergence(estate: estate, home: home, binaryPath: binaryPath,
                                         payloadDirectories: RequiredModels.payloadModelsDirectories(payloadDirectory: payloadDirectory),
                                         provideKey: provideKey, now: now, agentsHeldByParent: agentsHeld)
            }
        }

        // The resident daemon, the management console and (when the hold covers
        // it) the daemon provider bundle are stopped before any binary is
        // placed, and after convergence this process attempts the restart of
        // all of them once, whether the child converged, failed or died by a
        // signal (and at once, placing nothing, if any would not stop).
        // No hold (`--no-restart`, or a home launchctl may not serve): the
        // binaries are placed under running agents and the convergence's own
        // install routine restarts them unless `--no-restart`.
        let binaryPath: String
        #if os(macOS)
        if let hold = Self.upgradeAgentsHold(noRestart: noRestart, home: home) {
            binaryPath = try await hold.around {
                try await placeAndConverge(sourcePath: sourcePath, home: home, agentsHeld: true, inImage: convergeInImage)
            }
        } else {
            binaryPath = try await placeAndConverge(sourcePath: sourcePath, home: home, agentsHeld: false, inImage: convergeInImage)
        }
        #else
        binaryPath = try await placeAndConverge(sourcePath: sourcePath, home: home, agentsHeld: false, inImage: convergeInImage)
        #endif

        #if os(macOS)
        if isRemoteDownload {
            applyGatekeeperQuarantine(paths: [
                binaryPath,
                MootPaths.installedMgrBinaryURL(homeDirectory: home).path,
            ])
        }
        #endif

        print("\nUpgrade complete. Run `mootx01 status` to confirm.")

        // The encryption offer runs AFTER the agent hold has attempted the
        // restart of both services (or, with no hold, after convergence's own
        // restart unless `--no-restart`), so a decline leaves a fully
        // converged install, and an accept owns the whole stop → migrate →
        // restart sequence itself.
        offerEstateEncryptionIfNeeded(estate: estate, home: home, now: now)
    }

    private func runMatrixRecordsUpgrade(
        estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission,
        now: Date
    ) async throws {
        #if os(macOS)
        guard FileManager.default.fileExists(atPath: estate.databaseURL.path) else { return }
        let configuration: EstateConfiguration
        do {
            configuration = EstateConfiguration(estateID: UUID(),
                backend: .sqlite(url: estate.databaseURL, busyTimeout: 5.0),
                encryptionConfig: try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption)
        } catch {
            print("  ✗ matrix storage upgrade: \(error)")
            throw error
        }
        try await Self.quiesceEstate(estatePIDURL: estate.pidURL,
            step: "matrix storage upgrade", daemon: .launchd(homeDirectory: home)) {
            do {
                let preparation = try await Self.matrixRecordsUpgrade(configuration: configuration,
                    identityKeyStore: Self.identityKeyStore(for: estate), admission: admission, now: now)
                print("  ✓ matrix records prepared; required retirement and reclamation complete")
                for line in Self.grantReissueLines(preparation.grantUnreadableIDs) { print(line) }
                return
            } catch {
                print("  ✗ matrix storage upgrade failed: \(error); serving remains gated until upgrade succeeds")
                throw error
            }
        }
        #else
        return
        #endif
    }

    @discardableResult
    static func matrixRecordsUpgrade(configuration: EstateConfiguration,
                                     identityKeyStore: (any EstateIdentityKeyStore)?,
                                     admission: SchemaUpgradeAdmission,
                                     now: Date) async throws -> GLKMigrationPreparation {
        let newDatabase: NewEstateDatabase?
        if case let .sqlite(url, _) = configuration.backend {
            newDatabase = try EstateDatabaseClassifier.sqliteFile(at: url)
        } else {
            newDatabase = nil
        }
        let storage = try SQLiteStorage(configuration: configuration)
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
        var handle: EstateHandle?
        var queueStorage: SQLiteStorage?
        do {
            let opened: EstateHandle
            let preparation: GLKMigrationPreparation
            if let newDatabase {
                opened = try await kit.open(storage: storage, owner: owner,
                    identityKeyStore: identityKeyStore, now: now)
                handle = opened
                preparation = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: opened,
                    newDatabase: newDatabase, now: now)
            } else {
                let admitted = try await GLKMigrationCatalog.upgradeStorage(storage, admission: admission)
                opened = try await kit.open(storage: storage, owner: owner,
                    identityKeyStore: identityKeyStore, now: now)
                handle = opened
                let upgradeQueue = try await Self.estateUpgradeQueue(
                    configuration: configuration, admission: admission)
                queueStorage = upgradeQueue.storage
                Self.schemaStepRecorder?(.migrationChain)
                preparation = try await GLKMigrationCatalog.continueUpgrade(admitted, kit: kit, handle: opened,
                    admission: admission, queue: upgradeQueue.queue, now: now)
            }
            try await kit.wireGLKSubstores(for: opened, backingStorage: storage, now: now)
            try await kit.close(opened)
            await queueStorage?.close()
            await storage.close()
            return preparation
        } catch {
            if let handle { try? await kit.close(handle) }
            await queueStorage?.close()
            await storage.close()
            throw error
        }
    }

    private func runSchemaUpgrade(
        estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date
    ) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ schema upgrade failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "schema upgrade",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            var auditRepairRefused = false
            var auditRepairRan = false
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                if try EstateDatabaseClassifier.sqliteFile(at: estateURL) != nil {
                    print("  ✓ schema: no LocusKit ledger row; schema \(LocusKitSchema.version) is created on the first open")
                    return
                }
                let storage = try SQLiteStorage(configuration: configuration)
                let stored = try await storage.currentSchemaVersion(for: LocusKitSchema.kitID)
                let path = LocusKitSchema.upgradePath(storedVersion: stored)
                switch path {
                case .unsupported(let found):
                    print("  ✗ schema upgrade \(UpgradeCommand.unsupportedSchemaRefusal(found: found))")
                    await storage.close()
                    throw StepRefusal.unsupportedSchema(found)
                default: break
                }
                if estate.backend == .sqlite {
                    do {
                        let report = try await Self.repairAuditChronologyBeforeSchemaOpen(
                            storage: storage, admission: admission, now: now)
                        auditRepairRan = report != nil
                        if report != nil { Self.schemaStepRecorder?(.auditRepair) }
                        if let report, report.rowsRepaired > 0 || !report.rebuiltIndexes.isEmpty {
                            print("  ✓ schema: audit chronology repaired: \(report.rowsRepaired) row(s) restored, \(report.rebuiltIndexes.count) index(es) rebuilt")
                        }
                    } catch {
                        auditRepairRefused = true
                        print("  ✗ schema upgrade audit chronology repair refused: \(error)")
                        await storage.close()
                        throw error
                    }
                }
                if estate.backend == .sqlite, !auditRepairRan, path == .fresh {
                    print("  ✗ schema upgrade \(StepRefusal.notAnEstate.rendered)")
                    await storage.close()
                    throw StepRefusal.notAnEstate
                }
                Self.schemaStepRecorder?(.storageLayoutUpgrade)
                _ = try await upgradeStorageLayout(of: storage, admission: admission)
                var stampedFormat = false
                switch path {
                case .unsupported(let found):
                    throw StepRefusal.unsupportedSchema(found)
                case .current:
                    Self.schemaStepRecorder?(.schemaOpen)
                    try await LocusKitSchema.openCurrent(storage)
                    let formatStore = EstateFormatStore(storage: storage)
                    if try await formatStore.readIfPresent() == nil {
                        Self.schemaStepRecorder?(.formatStamp)
                        try await formatStore.stamp(.v1_0, now: now)
                        stampedFormat = true
                    }
                    print("  ✓ schema: already at LocusKit schema \(LocusKitSchema.version)\(stampedFormat ? "; estate format stamped 1.0 for the migration chain" : "")")
                case .fresh:
                    let formatStore = EstateFormatStore(storage: storage)
                    if auditRepairRan, try await formatStore.readIfPresent() == nil {
                        Self.schemaStepRecorder?(.formatStamp)
                        try await formatStore.stamp(.v1_0, now: now)
                        stampedFormat = true
                    }
                    print("  ✓ schema: no LocusKit ledger row\(stampedFormat ? "; estate format stamped 1.0 for the migration chain" : "")")
                case .upgrade(let from):
                    let undated = try await storage.rowStore.count(
                        table: "drawers", where: .isNull(Column(table: "drawers", name: "eventTime")))
                    Self.schemaStepRecorder?(.locusKitUpgrade)
                    let upgraded = try await upgradeLocusKitSchema(storage: storage, admission: admission,
                        resolveForeignKey: DrawerMappingForeignKeyResolver())
                    if let report = upgraded.identityBackfill {
                        print(Self.kgFactIdentityBackfillLine(report))
                    }
                    Self.schemaStepRecorder?(.schemaOpen)
                    try await LocusKitSchema.openCurrent(storage)
                    let after = try await storage.currentSchemaVersion(for: LocusKitSchema.kitID)
                    guard after == LocusKitSchema.version else {
                        let refusal = StepRefusal.schemaVersionMismatch(expected: LocusKitSchema.version, found: after)
                        print("  ✗ schema upgrade \(refusal.rendered). Run `mootx01 upgrade` to retry.")
                        await storage.close()
                        throw refusal
                    }
                    let formatStore = EstateFormatStore(storage: storage)
                    if try await formatStore.readIfPresent() == nil {
                        Self.schemaStepRecorder?(.formatStamp)
                        try await formatStore.stamp(.v1_0, now: now)
                        stampedFormat = true
                    }
                    let hopObjects = Self.ladderHopObjects(from: from)
                    let repaired = undated > 0
                        ? "; \(undated) memor\(undated == 1 ? "y" : "ies") with no event time took \(undated == 1 ? "its" : "their") creation time"
                        : ""
                    print("  ✓ schema: LocusKit \(from) → \(after) (\(hopObjects))\(repaired)\(stampedFormat ? "; estate format stamped 1.0 for the migration chain" : "")")
                }
                await storage.close()
                return
            } catch let refusal as StepRefusal {
                throw refusal
            } catch {
                if auditRepairRefused { throw error }
                print("""
                      ✗ schema upgrade failed: \(error)
                        Completed changes remain applied. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    /// Bring the trainable provider bases a populated estate carries
    /// (random-indexing and LSA in every build)
    /// onto the basis format this binary's codec writes. A basis row persisted
    /// under an earlier format version holds vectors pooled the old way; the
    /// corpus opens such a slot untrained and its open-time provider reconcile
    /// retrains it from the estate's content and re-embeds every row. This step
    /// runs that rebuild here, under the daemon quiesce, so it happens at
    /// upgrade time and is reported, rather than on the next serve open.
    ///
    /// Eligibility is a raw read of `corpus_provider_basis`: any part-0 row
    /// whose frame version byte differs from `basisFormatVersion`. An estate
    /// with no such table (it never held a trained basis) or with every row
    /// current is skipped. Idempotent: after one pass every row carries the
    /// current version and the step is a no-op. Runs BEFORE the span-encode
    /// step so that step's open does not absorb the rebuild unreported.
    ///
    /// `mootx01 upgrade` is the ONLY migration vehicle.
    /// Succeeds on completion or when there is nothing to converge. Throws on failure.
    private func runDensePoolingConvergence(estate: EstateRecord, home: URL, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ dense pooling convergence failed — estate key unavailable: \(error)")
            throw error
        }
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: estateURL, busyTimeout: 5.0),
            encryptionConfig: encryption
        )
        // Eligibility: a single read of the basis frames, before any quiesce.
        let stale: [String]
        do {
            let storage = try SQLiteStorage(configuration: configuration)
            stale = try await Self.staleFormatBasisProviders(storage: storage)
            await storage.close()
        } catch {
            print("""
                  ✗ dense pooling convergence: could not read corpus_provider_basis: \(error)
                    Run `mootx01 upgrade` to retry.
                """)
            throw error
        }
        if stale.isEmpty {
            print("  ✓ dense pooling: provider bases already at basis format v\(basisFormatVersion)")
            return
        }
        // Single-writer discipline: the resident daemon is stopped around
        // the work only when this is its estate (ResidentDaemonQuiesce
        // prints why when it is not). A nil result means the daemon would
        // not stop; the upgrade fails before this work and can be retried.
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "dense pooling convergence",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let storage = try SQLiteStorage(configuration: configuration)
                let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: owner,
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                // Wiring the corpus runs the open-time provider reconcile: every
                // slot whose persisted basis was refused for format skew opens
                // untrained, retrains from the estate's content, and re-covers
                // every row under the new basis before the wire returns.
                try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
                try await kit.close(handle)
                let remaining = try await Self.staleFormatBasisProviders(storage: storage)
                await storage.close()
                guard remaining.isEmpty else {
                    print("""
                          ✗ dense pooling convergence: \(remaining.joined(separator: ", ")) still at an earlier basis format after the rebuild.
                            Run `mootx01 upgrade` to retry.
                        """)
                    throw StepRefusal.denseProvidersStillStale(remaining)
                }
                print("  ✓ dense pooling convergence: \(stale.joined(separator: ", ")) retrained to basis format v\(basisFormatVersion); dense vectors re-embedded")
                return
            } catch let refusal as StepRefusal {
                // The still-stale refusal printed its own line above, the Rust port's; the
                // generic failure line below would report it a second time.
                throw refusal
            } catch {
                print("""
                      ✗ dense pooling convergence failed: \(error)
                        Recall keeps serving through the lexical and stateless lanes; the stale dense slots stay untrained until the rebuild completes. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    /// Provider keys (`model_id@model_version`) whose part-0 basis row carries
    /// a frame version other than `basisFormatVersion`, sorted. Empty when the
    /// table is absent (an estate that never held a trained basis) or every
    /// row is current.
    static func staleFormatBasisProviders(storage: any Storage) async throws -> [String] {
        // Only physical absence means no dense lane. Probe SQLite's catalog
        // explicitly: catching the basis SELECT would also hide a refused shape
        // or a storage read failure and incorrectly report a converged estate.
        let tables = try await storage.rowStore.count(table: "sqlite_master",
            where: .eq(Column(table: "sqlite_master", name: "name"), .text("corpus_provider_basis")))
        guard tables > 0 else { return [] }
        let rows = try await storage.rowStore.query(
            table: "corpus_provider_basis",
            where: .eq(Column(table: "corpus_provider_basis", name: "part_index"), .int(0)),
            orderBy: [], limit: nil, offset: nil)
        var stale: [String] = []
        for row in rows {
            guard case let .text(modelID)? = row["model_id"],
                  case let .text(modelVersion)? = row["model_version"],
                  case let .blob(basis)? = row["basis"] else { continue }
            if BasisBlobFrame.formatVersion(of: basis) != basisFormatVersion {
                stale.append("\(modelID)@\(modelVersion)")
            }
        }
        return stale.sorted()
    }

    /// Span encode (ENCODER_RERANK_CONTRACT §10, §12): encode spans for
    /// every drawer whose bit 27 is clear under the ACTIVE registry row, so a
    /// freshly upgraded estate reranks from its first query instead of
    /// waiting for the REM-ALPHA duty. The estate is opened through
    /// GeniusLocusKit first so `GLKMigrationCatalog.prepare` runs (it moves
    /// the vector tier's ledger rows to their SynapseKit ids before any store
    /// opens under the new id) and the corpus is wired; the batch work then
    /// runs through `SpanEncodeBackfill`. No active model, or a model whose
    /// directory or vocab check fails, is a clean skip: recall stays
    /// lexical-only and the next upgrade retries.
    ///
    /// `mootx01 upgrade` is the ONLY migration vehicle.
    /// Upgrade never creates content: spans are derived rows, not drawers.
    /// Succeeds on completion or when there is nothing to encode.
    private func runSpanEncodeBackfill(estate: EstateRecord, home: URL, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ span encode failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "span encode",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: owner,
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                // Migration writes the activation key: a CE 1.0.x estate arrives
                // at 20 with no `embedding_provider`, and only `provision` and
                // this upgrade step ever write it.
                // Written before wiring so this open already activates the
                // encoder; the next serve open does the same.
                if try await kit.provisionDefaultEncoderIfAbsent(for: handle) {
                    print("  ✓ encoder: span encoder is now the default recall stage (embedding_provider = encoder)")
                }
                try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
                // Closing the estate closes its storage connection with it, so
                // the backfill opens its own connection over the migrated file.
                // A fresh SQLiteStorage carries no table declarations until a
                // schema is opened on it, and the row store derives the
                // primary key of a delete from the declared table: the span
                // write replaces rows by deleting them first, so the vector
                // schema is declared here before the backfill touches the
                // table (the DrawerStore the backfill creates declares the
                // LocusKit schema itself).
                try await kit.close(handle)
                let backfillStorage = try SQLiteStorage(configuration: configuration)
                try await backfillStorage.open(schema: VectorStore.schemaDeclaration)
                let report = try await SpanEncodeBackfill.run(
                    storage: backfillStorage, dataDirectory: EstateCatalog.configurationDirectory, now: now,
                    computeUnit: EncoderSettings.bulkUnit(settingsDirectory: EncoderSettings.settingsDirectory(of: estate)))
                await backfillStorage.close()
                switch report {
                case .noActiveModel:
                    print("  ✓ span encode: no active encoder model registered; recall stays lexical-only")
                case .modelUnavailable(let reason):
                    print("  ✓ span encode: encoder unavailable (\(reason)); recall stays lexical-only until the model ships")
                case .encoded(let drawers, let spans, let remaining):
                    if drawers == 0 && remaining == 0 {
                        print("  ✓ span encode: every drawer is indexed under the active model")
                    } else {
                        print("  ✓ span encode: \(drawers) drawer(s), \(spans) span(s) written; \(remaining) drawer(s) still owed")
                    }
                }
                return
            } catch {
                print("""
                      ✗ span encode failed: \(error)
                        Recall keeps serving lexical-only; the duty encodes the remaining drawers. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    static let retiredDenseFamilyModelIDs = ["nmf-v1", "ppmi-v1", "fdc-v1"]

    private func runDerivationQualityRankBackfill(
        estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date
    ) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ derivation quality rank backfill failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "derivation quality rank backfill",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier),
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                let report = try await GLKMigrationCatalog.backfillDerivationQualityRanks(kit: kit, handle: handle, admission: admission)
                let spellings = try await GLKMigrationCatalog.normalizeDerivationOutcomeSpellings(kit: kit, handle: handle, admission: admission)
                let rewound = try await kit.rewindDerivationAcceptance(handle)
                try await kit.close(handle)
                await storage.close()
                print("  ✓ derivation quality ranks: \(report.backfilled) backfilled, "
                    + "\(report.current) already current, \(report.missing) without a result (of \(report.examined))")
                print("  ✓ derivation outcome spellings: \(spellings.results) results and "
                    + "\(spellings.acceptances) acceptances rewritten")
                print("  ✓ derivation acceptance: " + (rewound
                    ? "cursor rewound; the next receiver pass checks every received result again"
                    : "no cursor to rewind"))
                return
            } catch {
                print("""
                      ✗ derivation quality rank backfill failed: \(error)
                        Ranks already written stay. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    private func runCanonicalPayloadConvergence(
        estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date
    ) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ canonical payload convergence failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "canonical payload convergence",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier),
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                let report = try await GLKMigrationCatalog.convergeCanonicalPayloads(kit: kit, handle: handle, admission: admission)
                try await kit.close(handle)
                await storage.close()
                print("  ✓ canonical payloads: \(report.rewritten) rewritten to the shared format, "
                    + "\(report.current) already current, \(report.unreadable) unreadable (of \(report.examined))")
                return
            } catch {
                print("""
                      ✗ canonical payload convergence failed: \(error)
                        Rows already rewritten keep the shared format. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    private func runPreferenceTableMigration(
        estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date
    ) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let settingsDirectory = EncoderSettings.settingsDirectory(of: estate)
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ preference table migration failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "preference table migration",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            try await Self.preferenceTableMigration(
                estate: estate, encryption: encryption, settingsDirectory: settingsDirectory,
                catalogRecords: { try EstateCatalog.load().records }, admission: admission, now: now)
        }
        #else
        return
        #endif
    }

    static func preferenceTableMigration(estate: EstateRecord, encryption: EstateEncryptionConfig,
                                         settingsDirectory: URL,
                                         catalogRecords: @escaping @Sendable () throws -> [EstateRecord],
                                         admission: SchemaUpgradeAdmission,
                                         now: Date) async throws {
        do {
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: estate.databaseURL, busyTimeout: 5.0), encryptionConfig: encryption))
            let waiting = WaitingEstates()
            let report: PreferenceTableMigration.Report
            do {
                if try await ManifestRows.exists(in: storage) {
                    try await LocusKitSchema.openCurrent(storage, frozen: true)
                }
                let table = EstatePreferenceTable(storage: storage)
                let folded = try await ManifestPreferenceFold.run(
                    storage: storage, admission: admission, table: table, now: now)
                print(Self.manifestFoldLine(folded))
                report = try await PreferenceTableMigration.run(
                    settingsDirectory: settingsDirectory, table: table, admission: admission, now: now,
                    mayRemoveFromSettings: {
                        guard estate.kind == .registered else { return true }
                        do {
                            let pending = try await Self.importIntoOtherRegisteredEstates(
                                besides: estate, records: try catalogRecords(),
                                settingsDirectory: settingsDirectory, table: table, admission: admission, now: now)
                            await waiting.record(pending)
                            return pending.isEmpty
                        } catch {
                            await waiting.fail(error)
                            return false
                        }
                    })
                if let failure = await waiting.failure { throw failure }
            } catch {
                await storage.close()
                throw error
            }
            await storage.close()
            if report.found.isEmpty {
                print("  ✓ preference table: nothing to move from config.json")
            } else {
                let names = report.found.map(\.rawValue).joined(separator: ", ")
                print("  ✓ preference table: \(report.copied.count) of \(report.found.count) moved preference(s) copied (\(names))")
                if report.removedFromSettings {
                    print("  ✓ preference table: the moved keys are removed from config.json")
                } else {
                    let pending = await waiting.names.joined(separator: ", ")
                    print("  · preference table: config.json keeps the moved keys until these registered estates are upgraded: \(pending)")
                }
            }
        } catch let refusal as StepRefusal {
            print("mootx01 upgrade: \(refusal.rendered)")
            throw refusal
        } catch {
            print("""
                  ✗ preference table migration failed: \(error)
                    config.json is unchanged. Run `mootx01 upgrade` to retry.
                """)
            throw error
        }
    }

    /// Reclaim the vector rows nothing serves at schema 20 (ENCODER_RERANK
    /// CONTRACT §12): every row of the retired dense families and every row
    /// at a non-serving generation, then a VACUUM when anything was deleted.
    /// Opened through GeniusLocusKit first for the same ledger-id reason as
    /// the span-encode step. Idempotent: a reclaimed estate deletes nothing
    /// and skips the VACUUM.
    ///
    /// `mootx01 upgrade` is the ONLY migration vehicle.
    /// Succeeds on completion or when there is nothing to reclaim.
    private func runVectorReclaim(estate: EstateRecord, home: URL, now: Date) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }
        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ vector reclaim failed — estate key unavailable: \(error)")
            throw error
        }
        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "vector reclaim",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                let owner = OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
                let kit = GeniusLocusKit()
                let handle = try await kit.open(
                    storage: storage,
                    owner: owner,
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: now)
                // Closing the estate closes its storage connection with it, so
                // the reclaim opens its own connection over the migrated file.
                // The vector schema is declared on the fresh connection before
                // use: the reclaim deletes by the declared primary key, and a
                // bare connection has no declaration to derive it from.
                try await kit.close(handle)
                let reclaimStorage = try SQLiteStorage(configuration: configuration)
                try await reclaimStorage.open(schema: VectorStore.schemaDeclaration)
                let counts = try await Self.reclaimVectorRows(storage: reclaimStorage,
                    retiredModelIDs: Self.retiredDenseFamilyModelIDs)
                await reclaimStorage.close()
                if counts.retiredModelRows + counts.nonServingRows == 0 {
                    print("  ✓ vector reclaim: nothing to reclaim")
                } else {
                    print("  ✓ vector reclaim: \(counts.retiredModelRows) retired-family row(s), \(counts.nonServingRows) non-serving row(s) deleted; \(counts.reclaimedBytes) bytes returned to filesystem")
                }
                return
            } catch {
                print("""
                      ✗ vector reclaim failed: \(error)
                        Every serving row is untouched. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    private func runSharedContentReclaimIfPending(
        estate: EstateRecord, home: URL, admission: SchemaUpgradeAdmission, now: Date
    ) async throws {
        #if os(macOS)
        let estateURL = estate.databaseURL
        guard FileManager.default.fileExists(atPath: estateURL.path) else { return }

        let encryption: EstateEncryptionConfig
        do {
            encryption = try EstateOpenPosture.resolveWithKeyOrigin(for: estate).encryption
        } catch {
            print("  ✗ shared-content reclaim failed — estate key unavailable: \(error)")
            throw error
        }

        try await Self.quiesceEstate(
            estatePIDURL: estate.pidURL,
            step: "shared-content reclaim",
            daemon: .launchd(homeDirectory: home)
        ) { () async throws -> Void in
            do {
                let configuration = EstateConfiguration(
                    estateID: UUID(),
                    backend: .sqlite(url: estateURL, busyTimeout: 5.0),
                    encryptionConfig: encryption
                )
                let storage = try SQLiteStorage(configuration: configuration)
                try await migrateSchema(of: storage, to: SharedContentMigrationStore.schemaDeclaration,
                                        admission: admission)
                let kit = GeniusLocusKit()
                let owner = OwnerCredentials(ownerIdentifier: "mootx01-upgrade")
                let handle = try await kit.open(
                    storage: storage,
                    owner: owner,
                    identityKeyStore: Self.identityKeyStore(for: estate),
                    now: now
                )
                let report = try await kit.completeSharedContentReclaim(
                    handle: handle, admission: admission, now: now)
                try await kit.close(handle)
                if let report {
                    if report.reclaimedBytes > 0 {
                        print("  ✓ shared-content reclaim: \(report.reclaimedBytes) bytes returned to filesystem")
                    } else {
                        print("  ✓ shared-content reclaim: complete (maintenance ran, no pages to reclaim)")
                    }
                } else {
                    print("  ✓ shared-content reclaim: not pending")
                }
                return
            } catch let err as StorageMaintenanceError {
                print("""
                      ✗ shared-content reclaim: VACUUM failed — \(err)
                        The inventory trim completed (legacy vector keys cleared).
                        Freed pages are on the freelist and not yet returned to the filesystem.
                        Run `mootx01 upgrade` again to retry the VACUUM.
                    """)
                throw err
            } catch {
                print("""
                      ✗ shared-content reclaim failed: \(error)
                        Completed changes remain applied. Run `mootx01 upgrade` to retry.
                    """)
                throw error
            }
        }
        #else
        return
        #endif
    }

    private func offerEstateEncryptionIfNeeded(estate: EstateRecord, home: URL, now: Date) {
        #if os(macOS)
        let estateURL = estate.databaseURL

        // Only a registered estate, owned by this machine, may be encrypted.
        guard estate.kind == .registered else {
            print("  estate '\(estate.name)' is transient; only a registered estate can be encrypted")
            return
        }
        guard Self.encryptionOfferApplies(to: estate, fileState: EstateOpenPosture.fileState(at: estateURL)) else { return }

        guard isatty(fileno(stdin)) == 1 else { return }

        print("""

            Your memory estate at \(estateURL.path)
            is not encrypted at rest. mootx01 can encrypt it now: the estate is
            cloned into an encrypted copy, verified row-for-row, and swapped in
            at the same path. Your original is moved to the Trash afterwards.
            """)
        print("Encrypt the estate now? Type 'yes' to proceed: ", terminator: "")
        guard readLine()?.trimmingCharacters(in: .whitespaces) == "yes" else {
            print("Leaving the estate as it is. Run `mootx01 upgrade` again any time to encrypt it.")
            return
        }

        runEstateEncryptionMigration(estate: estate, home: home, now: now)
        #endif
    }

    #if os(macOS)
    private func runEstateEncryptionMigration(estate: EstateRecord, home: URL, now: Date) {
        let estateURL = estate.databaseURL
        let outcome = Self.encryptMigrationInOrder(
            clear: { try Self.clearPlaintextDeclarationBeforeKey(estate: estate) },
            provideKey: { try EstateOpenPosture.provideKeyWithOrigin(for: estate).key },
            migrate: { key in
                let resident = ResidentDaemonQuiesce.residentServes(pidURL: estate.pidURL)
                if !resident {
                    print(ResidentFinding.notServingLine(ResidentFinding.read(pidURL: estate.pidURL)))
                }
                print("Encrypting the estate\u{2026}")
                return try EstateEncryptionMigrator.migrate(
                    estateURL: estateURL,
                    key: key,
                    daemon: resident ? .launchd(homeDirectory: home) : .none)
            },
            record: { try Self.recordEncryptedAfterMigration(estate: estate, now: now) })

        switch outcome {
        case let .clearFailed(error):
            if let mismatch = error as? EstateOpenPosture.PostureMismatch {
                print(RequestedPosture.refusalLine(command: "upgrade", mismatch))
                return
            }
            print("""
                The plaintext declaration in \(EstateCatalogNames.manifest) could not be cleared (\(error)).
                Nothing was changed; the estate is untouched.
                """)
        case let .keyFailed(error, declarationCleared):
            let state = declarationCleared
                ? "The plaintext declaration was cleared; the estate file is untouched. Run `mootx01 upgrade` again to provide the key."
                : "The estate file is untouched."
            print("Could not provision an encryption key (\(error)).\n\(state)")
        case let .migrateFailed(error):
            print("""
                Migration failed: \(error)
                Your estate is still the plaintext original at \(estateURL.path) and
                remains fully usable. Run `mootx01 upgrade` to try again.
                """)
        case let .encrypted(result, recordFailure):
            print("  \u{2713} Estate encrypted in place at \(estateURL.path)")
            print("  \u{2713} Verified: \(result.counts)")
            if let recordFailure {
                print("""
                      \u{2717} The estate is encrypted, but \(EstateCatalogNames.manifest) was not updated: \(recordFailure)
                        Run `mootx01 upgrade` to retry.
                    """)
            }
            if result.swap.daemonWasRunning {
                if result.swap.daemonRestarted {
                    print("  \u{2713} Daemon restarted over the encrypted estate.")
                } else {
                    print("""
                          \u{2717} The daemon did not restart cleanly. Restart it manually:
                            launchctl kickstart -k gui/$(id -u)/com.mootx01.daemon
                        """)
                }
            }
            if let untrashed = result.swap.untrashedOriginalPath {
                print("""
                      \u{2717} The plaintext original could not be moved to the Trash.
                        It is STILL UNENCRYPTED at: \(untrashed)
                        Delete it yourself to finish the migration.
                    """)
            } else {
                print("""
                      \u{2713} Your original estate was moved to the Trash. That copy is
                        STILL UNENCRYPTED \u{2014} emptying the Trash is the final step
                        of this migration, not optional cleanup.
                    """)
            }
            for line in Self.stillUnencryptedSiblingLines(result.swap.siblings) {
                print(line)
            }
        }
    }
    #endif

    /// Refresh the Claude Code plugin cache and other hosts after an independent
    /// registry-backed Codex refresh. Only a registered, enabled Codex plugin is
    /// refreshed; its package can materialize without a loose plugin directory.
    /// The Codex check does not depend on Claude Code registration or version.
    ///
    /// For other hosts, "mootx01@mootx01" identifies the Claude Code plugin in
    /// installed_plugins.json, not the MCP server name. A missing Claude Code entry
    /// skips these hosts; a version equal to the current binary also skips them.
    /// A version mismatch refreshes only other hosts with existing plugin directories,
    /// addressing a stale cache that can cause the version_skew advisory.
    ///
    /// Refresh failures are non-fatal. The other-host refresh never creates a plugin
    /// directory for a host that has none; Codex follows its registry instead.
    ///
    /// Testing: the Codex refresh's runner is injectable through `codexPluginRunnerOverride`,
    /// so a test binds a stub and no `codex` process starts; `PluginDetector`,
    /// `DepthInstaller` and `MootPaths` stay static with no injectable seams, so there is
    /// no direct unit test of this helper, as for the `private` ones in this command
    /// class. UpgradeForwardingRouteTests reaches it through the real `run`.
    func updatePluginManifestIfNeeded(home: URL) {
        InstallConvergence.refreshInstalledCodexPlugin(home: home,
            binaryPath: MootPaths.installedBinaryURL(homeDirectory: home).path, runner: Self.codexPluginRunner())
        let pluginVersion = PluginDetector.installedVersion(
            pluginID: "mootx01@mootx01", homeDirectory: home)
        guard let pluginVersion else { return }
        guard pluginVersion != Mootx01.currentVersion else {
            print("  ✓ plugin manifest: already current (\(Mootx01.currentVersion))")
            return
        }
        let binaryPath = MootPaths.installedBinaryURL(homeDirectory: home).path
        for host in DepthInstaller.hostsWithExistingPluginDirectory(homeDirectory: home) where host.id != "codex" {
            do {
                // preserveRecordedPluginDisable: same posture as the install
                // routine's plugin step — the cache refresh keeps the
                // package current without overriding a recorded disable.
                _ = try DepthInstaller.apply(
                    clientID: host.id, depth: .plugin, homeDirectory: home,
                    binaryPath: binaryPath, preserveRecordedPluginDisable: true
                )
                print("  ✓ \(host.displayName): plugin manifest updated to \(Mootx01.currentVersion)")
            } catch {
                print("  ✗ \(host.displayName): could not update plugin manifest (non-fatal): \(error)")
            }
        }
    }

    #if os(macOS)
    private func runConvergence(estate: EstateRecord, home: URL, binaryPath: String,
                                payloadDirectories: [URL],
                                provideKey: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))?,
                                now: Date, agentsHeldByParent: Bool = false) async throws {
        try await Self.runInstallEstatePhase(
            route: .converge, options: Self.installOptions(noRestart: noRestart || agentsHeldByParent),
            steps: Self.installSteps(home: home, binaryURL: URL(fileURLWithPath: binaryPath),
                                     payloadDirectories: payloadDirectories),
            residentServes: ResidentDaemonQuiesce.residentServes(pidURL: estate.pidURL),
            finding: ResidentFinding.read(pidURL: estate.pidURL),
            daemon: .launchd(homeDirectory: home),
            beforeEstate: { removeRedundantCodexDirectEntry(home: home) },
            afterEstate: { convergeDaemonBundle(home: home) },
            statsStore: { await Self.upgradeStatsStoreStep() }
        ) { step in
            try await performEstateStep(step, route: .converge, estate: estate, home: home, provideKey: provideKey, now: now)
        }
    }

    // MARK: - daemon-bundle convergence (macOS)

    /// Converge the daemon provider bundle on upgrade. Once the signed bundle
    /// is present it supersedes the legacy raw-serve registration; booting the
    /// legacy job out first prevents concurrent writers during takeover.
    ///
    /// Idempotent: re-writing the same plist is the readback contract, and the
    /// census creates nothing.
    private func convergeDaemonBundle(home: URL) {
        #if os(macOS)
        // Census-site gate: verify the bundle executable's static code
        // signature BEFORE staging the disabled plist or running census.  The same
        // BundleSignatureVerifier used by ProviderOwnershipProbe is the single
        // authority so the three exec sites (owner-status, install-census,
        // upgrade-census) cannot diverge.
        //
        // A same-UID attacker could plant an unsigned binary at the bundle path.
        // Without this gate a planted binary would reach DaemonBundle.runReadOnlyMode
        // ("census") after only isExecutableFile — arbitrary code execution as the
        // census subprocess, with its output printed to the user.
        switch BundleSignatureVerifier.production.gate(homeDirectory: home) {
        case .absent:
            // No bundle in this release payload: nothing to converge.  Silent on
            // purpose — an upgrade from a payload without the bundle is the ordinary
            // case and not a fault.
            return
        case .unverified(let message):
            // Present but unverified: do NOT stage a plist or run census.  Skip
            // convergence and report the issue actionably.
            print("")
            print("  \(message)")
            print("    Daemon bundle convergence skipped until the signature is repaired.")
            return
        case .verified:
            break  // proceed to ownership probe and convergence below
        }

        // Probe before registering the bundle DISABLED.
        // An authenticated healthy bundled owner means upgrade is client-only —
        // skip bundle re-registration (same gate as install, same mandate).
        // An incompatible owner surfaces the verdict verbatim and skips
        // registration; NEVER starts a second provider.
        // Absent or unauthenticated: normal convergence proceeds.
        let ownerOutcome = ProviderOwnershipProbe().detect(homeDirectory: home)
        if ownerOutcome.requiresClientOnlyInstall {
            print("\n  \u{2713} Using MOOTx01-App resident provider — daemon bundle convergence skipped (C2).")
            return
        }
        if ownerOutcome.blocksInstallByVersionMismatch {
            if case .incompatible(let verdict) = ownerOutcome {
                print("\n  \u{26A0} Provider version mismatch: \(verdict.rawValue) — daemon bundle not re-registered. Resolve the mismatch before upgrading.")
            }
            return
        }
        // .absent or .unauthenticated: converge normally.
        // For .unauthenticated: any running process is left untouched.
        if case .unauthenticated = ownerOutcome {
            print("")
            print("  \u{26A0} A provider is present but could not be authenticated.")
            print("    Upgrading normally; the existing process is not stopped (C3).")
        }
        print("\nConverging the daemon provider bundle\u{2026}")
        LaunchAgent.uninstallDaemon(homeDirectory: home)
        switch LaunchAgent.activateDaemonBundleEnabled(homeDirectory: home) {
        case let .installed(plistPath, endpointURL):
            print("  \u{2713} Community daemon provider running (launchd: \(DaemonBundle.launchAgentLabel))")
            print("    MCP endpoint: \(endpointURL)")
            print("    LaunchAgent: \(plistPath)")
        case let .launchctlFailed(message):
            print("  \u{2717} Could not start the daemon provider bundle: \(message)")
            return
        case .binaryNotFound:
            print("  \u{2717} Daemon provider bundle executable is missing.")
            return
        case .installedDisabled:
            return
        }
        let census = DaemonBundle.runReadOnlyMode("census", homeDirectory: home)
        if let output = census.output, census.code == 0 {
            print("  Census (read-only, provider-reported):")
            print("    \(output)")
        } else {
            print("  \u{24D8} Census unavailable (provider exit \(census.code)).")
        }
        #endif
    }
    #endif
}
