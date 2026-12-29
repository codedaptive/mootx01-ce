// MootProductIdentity+Storage.swift — where the product keeps its configuration on this machine.

import Foundation
#if canImport(Security)
import Security
#endif

extension MootProductIdentity {

    // MARK: Storage

    /// Where the product keeps its configuration on this machine.
    public enum Storage {
        /// Folder name under Application Support: `com.mootx01.ce` in every
        /// build. The estate catalog and every install-wide file live under it.
        /// No code creates an Enterprise folder (open question, SPEC § 9).
        public static let applicationSupportFolder = product("ce")

        /// The catalog file inside the configuration directory, the folder
        /// that is the default database location on first run, the primary
        /// estate's name and the estate database file name. GeniusLocusKit's
        /// `EstateCatalogNames` reads these; the daemon provider's census,
        /// which cannot depend on the kit, spells the canonical estate path
        /// from them too, so the two cannot drift.
        public static let catalogFile = "estatecatalog.json"
        public static let databasesFolder = "databases"
        public static let defaultEstateName = "default"
        public static let estateDatabaseFile = "estate.sqlite"

        /// The community daemon's sidecar directory name, a subdirectory of
        /// the configuration directory beside `estatecatalog.json`. Sidecar
        /// JSON files (capture ledger, review state, Obsidian authorization,
        /// LAN state, estate metadata and operation state) live here.
        public static let communityDaemonFolder = "community-daemon"

        /// The per-user folder that holds the federation identity key files, one
        /// per estate. It sits under the configuration directory beside
        /// `databases`; `latticeFolder` is named with it but sits under
        /// Application Support. LocusKit never derives this path: the host passes
        /// it in (R-219 item 2).
        public static let identityFolder = "identity"

        /// Folder under Application Support for the lattice novel-token pool
        /// (`com.mootx01.lattice`), a machine-wide resource shared across
        /// installs rather than a per-install configuration file.
        public static let latticeFolder = product("lattice")

        /// The configuration folder name under `${XDG_DATA_HOME:-~/.local/share}`
        /// on Unix targets: the program name, as every program under
        /// `.local/share` is named. This module's Swift `configurationDirectory`
        /// never reads it (that folder is `applicationSupportFolder`). LatticeLib's
        /// `NovelPoolSubmitter` reads it on its non-Apple branch, outside this
        /// module; the fixture pins it so the Rust port's value matches.
        public static let unixDataFolder = "mootx01"

        /// `<home>/Library/Application Support/<applicationSupportFolder>`.
        /// Pure path arithmetic; touches nothing.
        public static func applicationSupportDirectory(homeDirectory: URL) -> URL {
            homeDirectory
                .appendingPathComponent("Library", isDirectory: true)
                .appendingPathComponent("Application Support", isDirectory: true)
                .appendingPathComponent(applicationSupportFolder, isDirectory: true)
                .standardizedFileURL
        }

        /// The home the configuration directory hangs off, decided by a fact
        /// about the running process (DECISION_INSTALL_TAKEOVER_2026-09-08):
        ///
        /// - unsandboxed (the CLI, its resident, moot-mgr, the direct
        ///   Developer ID provider shell): the user's home, so the CLI
        ///   family shares one catalog under `~/Library`;
        /// - sandboxed with the product's app group in its signed
        ///   entitlements (the Community or Pro app and its nested helper):
        ///   the group container, the one directory every member of a
        ///   signed family can reach, so the app and its daemon share one
        ///   catalog there;
        /// - sandboxed without the group (a build signed without it): the
        ///   process's own container, which is what `NSHomeDirectory()`
        ///   returns inside a sandbox.
        ///
        /// Never a build flag, never an environment value the operator sets:
        /// `APP_SANDBOX_CONTAINER_ID` is the marker the system itself places
        /// in a sandboxed process's environment. The group identifier is read
        /// from the process's own signed entitlement, expanded by the
        /// signature with the team prefix, never composed from a constant
        /// (a composed prefix would only hold on the machine it was written on).
        public static func processHome(
            environment: [String: String] = ProcessInfo.processInfo.environment,
            entitledGroups: [String] = signedApplicationGroups(),
            groupContainer: (String) -> URL? = { FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: $0) }
        ) -> URL {
            let ownHome = URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
            guard environment["APP_SANDBOX_CONTAINER_ID"] != nil else { return ownHome }
            guard let group = entitledGroups.first(where: { $0.hasSuffix(Apple.appGroup) }),
                  let container = groupContainer(group) else { return ownHome }
            return container.standardizedFileURL
        }

        /// `applicationSupportDirectory(homeDirectory: processHome())`: the
        /// one configuration directory this process's family shares.
        public static var configurationDirectory: URL {
            applicationSupportDirectory(homeDirectory: processHome())
        }

        /// The `com.apple.security.application-groups` of this process's
        /// signed entitlements, as the signature expanded them. Empty for an
        /// unsigned or unentitled process and on platforms other than macOS.
        public static func signedApplicationGroups() -> [String] {
            #if os(macOS)
            guard let task = SecTaskCreateFromSelf(nil),
                  let value = SecTaskCopyValueForEntitlement(task, "com.apple.security.application-groups" as CFString, nil),
                  let groups = value as? [String] else { return [] }
            return groups
            #else
            // iOS has no SecTask API; the app-group entitlement is resolved by
            // the host app, so this reader reports absent.
            return []
            #endif
        }
    }
}
