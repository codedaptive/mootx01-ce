// MootProductIdentity+Settings.swift — product settings read from and written to config.json.
// Kept whole past 150 lines: its private helpers and private init are shared by load, the seeder and both writers, and a Swift extension in another file cannot reach private members.

import Foundation
import CoreFoundation

extension MootProductIdentity {

    // MARK: Settings

    /// Product settings read from `config.json` at the root of the configuration
    /// directory. `mootx01 install` and `mootx01 upgrade` both seed
    /// `daemon.stats_store` through `seedDefaultsIfAbsent`; a value already set is
    /// never overwritten. All consumers read through this type so a single edit
    /// to `config.json` is reflected by every component. A `config.json` that the
    /// readability rule refuses (`ConfigJSONText`) reads as defaults, and the
    /// writers and the seeder refuse to change it.
    ///
    /// JSON shape (all keys are optional; unknown keys are silently ignored):
    /// ```json
    /// {
    ///   "daemon": { "stats_store": "<absolute-path>" },
    ///   "context_distill": {
    ///     "reference_expansion_max_bytes": <int>,
    ///     "reference_expansion_max_ratio": <int>
    ///   },
    ///   "duties": {
    ///     "fact_extraction_batch": <int>,
    ///     "subject_backfill_batch": <int>,
    ///     "fact_source_lease_seconds": <int>,
    ///     "fact_extraction_cadence_seconds": <int>,
    ///     "anomaly_sweep_chests": <int>,
    ///     "chest_rebin_batch": <int>
    ///   },
    ///   "mootai": { "idle_seconds": <int>, "maximum_requests": <int> },
    ///   "signal_log": "<path>", "signal_log_run": "<run id>",
    ///   "models": { "release_catalog": "<URL>" }
    /// }
    /// ```
    /// `models.release_catalog` names the model release catalog
    /// (`modelsReleaseCatalogURL`).
    public struct Settings: Sendable {

        /// The name of the settings file inside the configuration directory.
        static let fileName = "config.json"

        /// JSON key path for the daemon stats-store setting, as a display string.
        /// The actual parsing reads `json["daemon"]["stats_store"]`.
        static let daemonStatsStoreKeyPath = "daemon.stats_store"

        // MARK: Resolved values

        /// Override path for the daemon stats store (`daemon.stats_store`).
        /// `nil` means the key was absent — the consumer should fall back to
        /// the platform-default path (`<config-dir>/moot-mgr/stats.sqlite`).
        /// An empty string in the file is treated the same as absent.
        public let daemonStatsStore: String?

        // MARK: Fact-extraction resolved values

        public let factExtractionCoreAIAsset: String?
        public let factExtractionCoreAITokenizer: String?
        public let factExtractionCoreAIPrecision: String?
        public let factExtractionModelVersion: String?
        public let factExtractionNativePackage: String?

        // MARK: Duty limits (`duties` object; GeniusLocusKit § DUTY_LIFECYCLE)

        /// `duties.fact_extraction_batch`: sources per fact-extraction batch (default 16).
        public let dutyFactExtractionBatch: Int
        /// `duties.subject_backfill_batch`: rows per subject sweep (default 32: one batch of ~10 s Apple calls fits the cadence).
        public let dutySubjectBackfillBatch: Int
        /// `duties.fact_source_lease_seconds`: the per-source in-flight fence while a
        /// model call runs (default 120; it must exceed the extractor's request timeout).
        public let dutyFactSourceLeaseSeconds: Int
        /// `duties.fact_extraction_cadence_seconds`: the resident's Signal 14 period (default 3600).
        public let dutyFactExtractionCadenceSeconds: Int
        /// `duties.anomaly_sweep_chests`: containers scored per anomaly-sweep batch (default 8).
        public let dutyAnomalySweepChests: Int
        /// `duties.chest_rebin_batch`: rooms re-binned per chest-rebin batch (default 1).
        public let dutyChestRebinBatch: Int

        // MARK: The mootai child's limits (`mootai` object)

        /// `mootai.idle_seconds`: seconds with nothing in flight before the
        /// mootai child exits (default 120).
        public let mootaiIdleSeconds: Int
        /// `mootai.maximum_requests`: answers after which the mootai child is
        /// recycled (default 256).
        public let mootaiMaximumRequests: Int

        /// Maximum expanded reference output bytes (`context_distill.reference_expansion_max_bytes`).
        public let contextDistillReferenceExpansionMaxBytes: Int
        /// Maximum output/input UTF-8 expansion ratio (`context_distill.reference_expansion_max_ratio`).
        public let contextDistillReferenceExpansionMaxRatio: Int

        /// Absolute path of the recall signal log (`signal_log` in
        /// config.json): when present, every union-best matrix-aware recall
        /// appends one JSON line per scored candidate (GeniusLocusKit
        /// `recall_signal_log`). Absent or empty → no log.
        public let signalLog: String?

        /// The run id the signal log's query headers carry (`signal_log_run`
        /// in config.json): the harness's join key with its answer file.
        /// Absent or empty → no run id.
        public let signalLogRun: String?

        // MARK: Model releases

        /// The release catalog's URL when `models.release_catalog` is absent or empty: the
        /// product repository, where model assets ship as `models-*` pre-releases.
        public static let defaultModelsReleaseCatalogURL =
            "https://github.com/codedaptive/mootx01-ce/releases/download/models-catalog/catalog.json"

        /// `models.release_catalog`: the URL of the release catalog that lists,
        /// per model, the current weights ID, the file URLs, their sha256
        /// values and the minimum app version. `defaultModelsReleaseCatalogURL`
        /// when absent or empty.
        public let modelsReleaseCatalogURL: String

        // MARK: Loading

        /// Load settings from `config.json` in the given configuration directory.
        ///
        /// A missing file gives the same values as `{}`. So does a file that
        /// `ConfigJSONText.readable` refuses: every setting holds its default and no
        /// value is read from it. That covers an empty or whitespace-only file, a byte
        /// order mark, a repeated key, a trailing comma, an out-of-bound number, UTF-16,
        /// a control byte, nesting past 64 levels and invalid UTF-8. Readable text whose
        /// top level is not a JSON object gives the same values too.
        ///
        /// Absent or empty optional string keys read as `nil`. An integer key keeps
        /// its default unless it holds a positive whole number: an absent key, a
        /// non-positive value, a boolean, a string or a float literal (even
        /// whole-valued) all keep the default. The release catalog URL takes
        /// `defaultModelsReleaseCatalogURL` when absent or empty. Unknown keys are
        /// silently ignored.
        ///
        /// A symbolic `config.json` is read through the link as the kernel does, so a chain
        /// the kernel refuses to read through reads as missing and `load` returns defaults.
        ///
        /// - Parameter configurationDirectory: The directory that contains
        ///   `config.json`. Defaults to `Storage.configurationDirectory`, the
        ///   one shared by all components in this product family.
        /// - Returns: A `Settings` value with whatever keys were found.
        public static func load(
            configurationDirectory: URL = Storage.configurationDirectory
        ) -> Settings {
            readSettings(from: configurationDirectory.appendingPathComponent(fileName))
        }

        /// Read the settings from the file at `url`, as the URL names it. A symbolic link
        /// in `url` is followed by the kernel, which gives up on a chain longer than its
        /// limit, so such a chain reads as missing and the defaults come back. `load`
        /// reads this way; the seeder passes the resolved path instead (see
        /// `resolvedWritePath`), so its check sees the file that the write replaces.
        private static func readSettings(from url: URL) -> Settings {
            // The readability rule runs before any key is read. A file it refuses
            // is read as defaults, so no key in it is trusted, including one that a
            // lenient parse would find.
            guard
                let data = try? Data(contentsOf: url),
                ConfigJSONText.readable(data),
                let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any]
            else {
                return Settings(
                    daemonStatsStore: nil,
                    factExtractionCoreAIAsset: nil,
                    factExtractionCoreAITokenizer: nil,
                    factExtractionCoreAIPrecision: nil,
                    factExtractionModelVersion: nil,
                    modelsReleaseCatalogURL: defaultModelsReleaseCatalogURL)
            }
            let daemon = root["daemon"] as? [String: Any]
            let statsStore = daemon?["stats_store"] as? String
            // Treat an empty string the same as absent — a manually-cleared
            // value should not produce an empty path string downstream.
            let storeOrNil = statsStore.flatMap { $0.isEmpty ? nil : $0 }
            let factExtraction = root["fact_extraction"] as? [String: Any]
            let coreaiAsset = (factExtraction?["coreai_asset"] as? String)
                .flatMap { $0.isEmpty ? nil : $0 }
            let coreaiTokenizer = (factExtraction?["coreai_tokenizer"] as? String)
                .flatMap { $0.isEmpty ? nil : $0 }
            let coreaiPrecision = (factExtraction?["coreai_precision"] as? String)
                .flatMap { $0.isEmpty ? nil : $0 }
            let modelVersion = (factExtraction?["model_version"] as? String)
                .flatMap { $0.isEmpty ? nil : $0 }
            let distill = root["context_distill"] as? [String: Any]
            // `duties` — batch limits and the fact source lease (§ DUTY_LIFECYCLE).
            // A non-positive or malformed value keeps the default.
            let duties = root["duties"] as? [String: Any]
            // `mootai` — the mootai child's limits; a non-positive or malformed value keeps the default.
            let mootai = root["mootai"] as? [String: Any]
            let catalog = ((root["models"] as? [String: Any])?["release_catalog"] as? String)
                .flatMap { $0.isEmpty ? nil : $0 } ?? defaultModelsReleaseCatalogURL
            return Settings(
                daemonStatsStore: storeOrNil,
                factExtractionCoreAIAsset: coreaiAsset,
                factExtractionCoreAITokenizer: coreaiTokenizer,
                factExtractionCoreAIPrecision: coreaiPrecision,
                factExtractionModelVersion: modelVersion,
                factExtractionNativePackage: (factExtraction?["native_package"] as? String).flatMap { $0.isEmpty ? nil : $0 },
                signalLog: (root["signal_log"] as? String).flatMap { $0.isEmpty ? nil : $0 },
                signalLogRun: (root["signal_log_run"] as? String).flatMap { $0.isEmpty ? nil : $0 },
                modelsReleaseCatalogURL: catalog,
                contextDistillReferenceExpansionMaxBytes: positiveIntegerOrDefault(distill?["reference_expansion_max_bytes"], fallback: 8_388_608),
                contextDistillReferenceExpansionMaxRatio: positiveIntegerOrDefault(distill?["reference_expansion_max_ratio"], fallback: 64),
                dutyFactExtractionBatch: positiveIntegerOrDefault(duties?["fact_extraction_batch"], fallback: 16),
                dutySubjectBackfillBatch: positiveIntegerOrDefault(duties?["subject_backfill_batch"], fallback: 32),
                dutyFactSourceLeaseSeconds: positiveIntegerOrDefault(duties?["fact_source_lease_seconds"], fallback: 120),
                dutyFactExtractionCadenceSeconds: positiveIntegerOrDefault(duties?["fact_extraction_cadence_seconds"], fallback: 3600),
                dutyAnomalySweepChests: positiveIntegerOrDefault(duties?["anomaly_sweep_chests"], fallback: 8),
                dutyChestRebinBatch: positiveIntegerOrDefault(duties?["chest_rebin_batch"], fallback: 1),
                mootaiIdleSeconds: positiveIntegerOrDefault(mootai?["idle_seconds"], fallback: 120),
                mootaiMaximumRequests: positiveIntegerOrDefault(mootai?["maximum_requests"], fallback: 256))
        }

        // MARK: Writing

        @discardableResult
        public static func seedDefaultsIfAbsent(
            defaultStatsStorePath: String,
            configurationDirectory: URL = Storage.configurationDirectory
        ) -> Bool {
            guard let config = try? readConfigRoot(in: configurationDirectory) else { return false }
            if let daemon = config.root?["daemon"], !(daemon is [String: Any]) { return false }
            if readSettings(from: URL(fileURLWithPath: config.target)).daemonStatsStore != nil { return true }
            var root = config.root ?? [:]
            var daemon = root["daemon"] as? [String: Any] ?? [:]
            daemon["stats_store"] = defaultStatsStorePath
            root["daemon"] = daemon
            try? FileManager.default.createDirectory(at: configurationDirectory, withIntermediateDirectories: true)
            return (try? encodeAndReplace(root, atResolvedPath: config.target)) != nil
        }

        static func replaceAtomically(_ data: Data, atResolvedPath target: String) throws {
            let keptMode = try existingPermissions(target)
            let directory = (target as NSString).deletingLastPathComponent
            let name = (target as NSString).lastPathComponent
            // The random part keeps the sibling's name clear of existing entries, and
            // O_EXCL makes creation fail rather than overwrite one that exists anyway.
            let temporary = directory + "/." + name + "." + UUID().uuidString + ".tmp"
            // With a kept mode the sibling starts at mode 0 and is given that mode before
            // any byte is written, so it is never wider than the file it replaces. With
            // no file to keep, 0o666 is passed through the umask, the default file mode.
            let createMode: mode_t = keptMode == nil ? 0o666 : 0
            var fd = open(temporary, O_WRONLY | O_CREAT | O_EXCL, createMode)
            guard fd >= 0 else { throw posixError(errno, temporary) }
            // The cleanup below is registered only once the O_EXCL create has succeeded.
            // A failed create throws above and never reaches it, so a same-named entry that
            // some other process made is not removed. `committed` turns true only after the
            // rename; until then the cleanup unlinks the sibling.
            var committed = false
            defer {
                if fd >= 0 { _ = close(fd) }
                if !committed { _ = unlink(temporary) }
            }
            // `fchmod` sets the exact bits, where `open` would have masked them by the umask.
            if let mode = keptMode, fchmod(fd, mode) != 0 { throw posixError(errno, temporary) }
            try writeAll(data, to: fd, path: temporary)
            guard fsync(fd) == 0 else { throw posixError(errno, temporary) }
            let closed = close(fd)
            fd = -1
            guard closed == 0 else { throw posixError(errno, temporary) }
            guard rename(temporary, target) == 0 else { throw posixError(errno, target) }
            committed = true
        }

        /// The path a write to `url` lands on: `url` followed through its symbolic links
        /// one hop at a time, examining each hop with `lstat`. A non-link or `ENOENT`
        /// ends the chain; any other errno throws, including `EACCES` for an unsearchable
        /// directory and `ENOTDIR` for a non-directory component. The end need not exist.
        /// A chain still a link after 40 hops throws `ELOOP`, so a cycle ends here.
        ///
        /// A relative destination is resolved against the directory of the link that
        /// stores it, by joining the two as strings. The kernel then resolves any `..`
        /// against the physical directories, exactly as it would for that link, so the
        /// path is not normalised here.
        ///
        /// The seeder, writer and remover resolve first and then read and write the path
        /// each gets back. The kernel has a read limit on a long link chain, below the 40-hop
        /// cap here, so a read through `url` itself would miss a chain this function follows.
        private static func resolvedWritePath(_ url: URL) throws -> String {
            let maximumLinkHops = 40
            var path = url.path
            var hops = 0
            while try isSymbolicLink(path) {
                guard hops < maximumLinkHops else { throw posixError(ELOOP, url.path) }
                let destination = try FileManager.default.destinationOfSymbolicLink(atPath: path)
                if destination.hasPrefix("/") {
                    path = destination
                } else {
                    path = (path as NSString).deletingLastPathComponent + "/" + destination
                }
                hops += 1
            }
            return path
        }

        static func resolvedConfigPath(in configurationDirectory: URL) throws -> String {
            try resolvedWritePath(configurationDirectory.appendingPathComponent(fileName))
        }

        /// True when `lstat` identifies `path` itself as a symbolic link, including a
        /// dangling link. `ENOENT` also returns false; any other examination failure throws.
        private static func isSymbolicLink(_ path: String) throws -> Bool {
            var info = stat()
            guard lstat(path, &info) == 0 else {
                if errno == ENOENT { return false }
                throw posixError(errno, path)
            }
            return info.st_mode & mode_t(S_IFMT) == mode_t(S_IFLNK)
        }

        /// The permission bits (`st_mode & 0o777`) of the file at `path`, or nil when no
        /// file exists there. `path` is a resolved path, never a link, so `stat` reads the
        /// file itself. Any other failure to stat is thrown, since the write could not
        /// succeed either.
        private static func existingPermissions(_ path: String) throws -> mode_t? {
            var info = stat()
            guard stat(path, &info) == 0 else {
                if errno == ENOENT { return nil }
                throw posixError(errno, path)
            }
            return info.st_mode & 0o777
        }

        /// Write every byte of `data` to `fd`, retrying partial writes and interrupted
        /// calls. A zero-byte write of a non-empty buffer is treated as an I/O error so
        /// the loop cannot spin.
        private static func writeAll(_ data: Data, to fd: Int32, path: String) throws {
            try data.withUnsafeBytes { (buffer: UnsafeRawBufferPointer) throws in
                guard let base = buffer.baseAddress else { return }
                var offset = 0
                while offset < buffer.count {
                    let written = write(fd, base + offset, buffer.count - offset)
                    if written > 0 {
                        offset += written
                        continue
                    }
                    if written < 0 && errno == EINTR { continue }
                    throw posixError(written < 0 ? errno : EIO, path)
                }
            }
        }

        /// A POSIX failure as an `NSError` in the POSIX domain, carrying the path it
        /// failed on, so its description reads as the system's message for `code`.
        private static func posixError(_ code: Int32, _ path: String) -> NSError {
            NSError(domain: NSPOSIXErrorDomain, code: Int(code), userInfo: [NSFilePathErrorKey: path])
        }

        public static func removeValues(
            _ keys: [String],
            fromSection section: String,
            configurationDirectory: URL = Storage.configurationDirectory
        ) throws {
            let (target, existing) = try readConfigRoot(in: configurationDirectory)
            guard var root = existing, let current = root[section] else { return }
            guard var object = current as? [String: Any] else { throw WriteError("config.json \(section) is not a JSON object") }
            guard keys.contains(where: { object[$0] != nil }) else { return }
            for key in keys { object.removeValue(forKey: key) }
            if object.isEmpty { root.removeValue(forKey: section) } else { root[section] = object }
            try encodeAndReplace(root, atResolvedPath: target)
        }

        // JSON booleans, float literals (any number written with a fraction or
        // an exponent, including whole-valued ones such as 16.0 or 1e3), and
        // out-of-range integers are rejected. JSONSerialization hands back
        // an NSNumber whose CFNumber type is a float for every such literal,
        // which is what the CFNumberIsFloatType guard keys on; `Int(stringValue)`
        // alone would read 16.0 as 16. A nonpositive integer is rejected too:
        // `positiveIntegerOrDefault` returns the fallback for it.
        private static func positiveIntegerOrDefault(_ value: Any?, fallback: Int) -> Int {
            guard let number = value as? NSNumber,
                  CFGetTypeID(number) != CFBooleanGetTypeID(),
                  !CFNumberIsFloatType(number as CFNumber),
                  let integer = Int(number.stringValue), integer > 0 else { return fallback }
            return integer
        }

        // MARK: Private init

        private init(
            daemonStatsStore: String?,
            factExtractionCoreAIAsset: String?,
            factExtractionCoreAITokenizer: String?,
            factExtractionCoreAIPrecision: String?,
            factExtractionModelVersion: String?,
            factExtractionNativePackage: String? = nil,
            signalLog: String? = nil,
            signalLogRun: String? = nil,
            modelsReleaseCatalogURL: String,
            contextDistillReferenceExpansionMaxBytes: Int = 8_388_608,
            contextDistillReferenceExpansionMaxRatio: Int = 64,
            dutyFactExtractionBatch: Int = 16,
            dutySubjectBackfillBatch: Int = 32,
            dutyFactSourceLeaseSeconds: Int = 120,
            dutyFactExtractionCadenceSeconds: Int = 3600,
            dutyAnomalySweepChests: Int = 8,
            dutyChestRebinBatch: Int = 1,
            mootaiIdleSeconds: Int = 120,
            mootaiMaximumRequests: Int = 256
        ) {
            self.daemonStatsStore = daemonStatsStore
            self.factExtractionCoreAIAsset = factExtractionCoreAIAsset
            self.factExtractionCoreAITokenizer = factExtractionCoreAITokenizer
            self.factExtractionCoreAIPrecision = factExtractionCoreAIPrecision
            self.factExtractionModelVersion = factExtractionModelVersion
            self.factExtractionNativePackage = factExtractionNativePackage
            self.signalLog = signalLog
            self.signalLogRun = signalLogRun
            self.modelsReleaseCatalogURL = modelsReleaseCatalogURL
            self.contextDistillReferenceExpansionMaxBytes = contextDistillReferenceExpansionMaxBytes
            self.contextDistillReferenceExpansionMaxRatio = contextDistillReferenceExpansionMaxRatio
            self.dutyFactExtractionBatch = dutyFactExtractionBatch
            self.dutySubjectBackfillBatch = dutySubjectBackfillBatch
            self.dutyFactSourceLeaseSeconds = dutyFactSourceLeaseSeconds
            self.dutyFactExtractionCadenceSeconds = dutyFactExtractionCadenceSeconds
            self.dutyAnomalySweepChests = dutyAnomalySweepChests
            self.dutyChestRebinBatch = dutyChestRebinBatch
            self.mootaiIdleSeconds = mootaiIdleSeconds
            self.mootaiMaximumRequests = mootaiMaximumRequests
        }
    }
}
