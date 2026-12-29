// DbCommand.swift
//
// Estate lifecycle through the catalog: create, register, unregister, mount,
// unmount, list, open (activate), delete.
//
// An estate is a directory holding its files and its manifest (`estate.json`);
// its registered name need not match the directory's leaf. `EstateCatalog` knows
// where estates are. Create and register check the catalog's registered lookup
// first: a registered name or a path to a registered directory names that record.
// Create and register refuse a match. For an unmatched selector, a bare name means
// the default database location under the configuration directory; a pathname
// means exactly that place.
//
//   db create <name>            create at the default location and register it
//   db create <dir>/<name>      create at that place, unregistered and therefore
//                               plaintext (`--no-encrypt` required); `--db
//                               <dir>/<name>` attaches it
//   db register <value>         register an estate that already exists
//   db unregister <name>        forget a registered estate; files untouched
//   db mount <name>             record a registered estate as mounted in the catalog
//   db unmount <name>           remove a registered estate's mount from the catalog
//   db list                     the catalog, active first, mounted estates marked
//   db open <name>              make a registered estate the active one
//   db delete <name>            remove a registered estate's files and record,
//                               after owner authentication (macOS only)
//
// This file holds several of the `db` commands because source-text tests read
// them here: EstatePostureCallSiteTests reads DbCreateCommand's `--no-encrypt`
// flag, EncryptionPendingNoticeTests reads DbListCommand and DbOpenCommand, and
// DbDeleteOffMacOSRefusalSourceTests reads DbDeleteCommand.run. That text must
// stay at this path, so the file passes 150 lines. The other `db` commands and
// these commands' helpers each live in a file named for them.

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootEstateOpen
#if os(macOS)
import LocusKit
#endif

struct DbCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "db",
        abstract: "Manage estate databases.",
        subcommands: [
            DbCreateCommand.self,
            DbRegisterCommand.self,
            DbUnregisterCommand.self,
            DbMountCommand.self,
            DbUnmountCommand.self,
            DbListCommand.self,
            DbOpenCommand.self,
            DbDeleteCommand.self,
        ]
    )
}

// MARK: - db create <value>

struct DbCreateCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "create",
        abstract: "Create a new estate: a name at the default location (registered), or <dir>/<name> at that place (unregistered). Refuses any registered name or path."
    )

    @Argument(help: "Estate name, or <dir>/<name>.")
    var value: String

    /// Same opt-out shape as `mootx01 install --no-encrypt`, deliberately: the two
    /// estate-creating surfaces must not disagree about the default.
    @Flag(name: .long, help: "Create the estate WITHOUT at-rest encryption. The estate database is stored unencrypted. Default is encrypted (SQLCipher whole-database, key held in the Keychain). Run `mootx01 upgrade` at any time to encrypt an unencrypted estate.")
    var noEncrypt: Bool = false

    func run() async throws {
        var catalog = try EstateOpen.catalog(selecting: nil)
        #if os(macOS)
        // Only a key this create minted may be disposed on failure, and only
        // after cleanup has removed its estate directory.
        let provider: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))? = {
            try EstateOpenPosture.provideKeyWithOrigin(for: $0)
        }
        #else
        // Off macOS there is no Keychain, so no key is provided. The manifest
        // still records the posture.
        let provider: ((EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin))? = nil
        #endif
        let created = try Self.performCreate(
            value: value, noEncrypt: noEncrypt, now: Date(),
            provideKey: provider,
            disposeKey: { EstateOpenPosture.disposeKey(databaseURL: $0) },
            catalog: &catalog)
        let record = created.record
        let registered = created.registered

        let posture = noEncrypt ? "UNENCRYPTED, --no-encrypt" : "encrypted at rest"
        print("Created estate '\(record.name)' at \(record.directory.path) (\(posture)).")
        if noEncrypt { print("  Run `mootx01 upgrade` at any time to encrypt it.") }
        if registered {
            print("Run `mootx01 db open \(record.name)` to make it the active estate.")
        } else {
            print("Unregistered: attach it with `--db \(record.directory.path)`, or `mootx01 db register \(record.directory.path)`.")
        }
    }
}

// MARK: - db list

struct DbListCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "list",
        abstract: "List the registered estates, active first, marking the mounted ones."
    )

    func run() async throws {
        let catalog = try EstateOpen.catalog(selecting: nil)
        print("Estates (default location \(catalog.defaultLocation.path)):")
        for (index, record) in catalog.records.enumerated() {
            // records[0] is the active estate. It is always mounted, so it is marked
            // active and never as mounted.
            let marker: String
            if index == 0 {
                marker = " (active)"
            } else if catalog.isMounted(name: record.name) {
                marker = " (mounted)"
            } else {
                marker = ""
            }
            print("  \(record.name)\(marker)  \(record.directory.path)")
            // Encryption-pending notice (MOOTX01_CLI_SPEC § 5.9): a plaintext estate with a key that exists for it, under its row.
            let report = EncryptionPendingNotice.dbReport(for: record, indent: "    ")
            if let line = report.stdout { print(line) }
            if let warning = report.stderr { Logging.stderr.log(warning) }
        }
    }
}

// MARK: - db open <name>

struct DbOpenCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "open",
        abstract: "Make a registered estate the active one (used by serve, drain, dream, query and status)."
    )

    @Argument(help: "Registered estate name.")
    var name: String

    func run() async throws {
        var catalog = try EstateOpen.catalog(selecting: nil)
        let selector = try EstateCatalog.EstateSelector(name)
        guard selector.path == nil else {
            throw DbRefusal("`db open` takes a registered name; register '\(name)' first with `mootx01 db register`, or attach it for one invocation with `--db \(name)`.")
        }
        guard let record = catalog.record(named: selector.name) else {
            throw DbRefusal("no estate named '\(selector.name)' is registered. Run `mootx01 db list`.")
        }
        try catalog.activate(name: selector.name)
        print("Active estate set to '\(selector.name)'.")
        // Encryption-pending notice after activation, on stdout (MOOTX01_CLI_SPEC § 5.9).
        let report = EncryptionPendingNotice.dbReport(for: record, indent: "")
        if let line = report.stdout { print(line) }
        if let warning = report.stderr { Logging.stderr.log(warning) }
    }
}

// MARK: - db delete <name>

/// `db delete <name>`: remove a registered estate's files and its record.
///
/// Deleting an estate is irreversible, so it is gated on owner
/// authentication (ADR-025): on macOS the operating system attests the
/// owner through LocalAuthentication (`.deviceOwnerAuthentication`, the same
/// mechanism as `mootx01 unlock`). `--yes` skips only the typed confirmation;
/// it never skips the authentication. Every platform checks the catalog for
/// unknown, default, active and mounted estates first. Off macOS there is no
/// owner authentication in this port, so a deletable name is then refused
/// rather than falling back to the typed confirmation alone.
struct DbDeleteCommand: AsyncParsableCommand {
    static let configuration = CommandConfiguration(
        commandName: "delete",
        abstract: "Delete a registered estate: its files and its record. Requires owner authentication (macOS only). The active estate and a mounted estate cannot be deleted."
    )

    @Argument(help: "Registered estate name. Cannot delete the active estate (activate another first), a mounted estate (unmount it first) or 'default' (use uninstall --purge).")
    var name: String

    @Flag(name: .shortAndLong, help: "Skip the typed confirmation prompt. Owner authentication is still required.")
    var yes: Bool = false

    func run() async throws {
        #if os(macOS)
        // Read once: the instant the estate-ID read opens the estate at.
        let now = Date()
        var catalog = try EstateOpen.catalog(selecting: nil)
        try await Self.performDelete(
            name: name, yes: yes,
            authority: LocalAuthenticationAuthority(),
            confirm: Self.typedConfirmation,
            disposeKey: { EstateOpenPosture.disposeKey(databaseURL: $0) },
            readEstateID: { try await Self.readEstateID(of: $0, identityKeyStore: KeychainEstateIdentityKeyStore(), now: now) },
            disposeIdentityKey: { try GeniusLocusKit.disposeEstateIdentityKey(forEstateID: $0) },
            catalog: &catalog)
        #else
        // Opening the catalog reads it, or creates it on first use, as in Rust.
        // Check catalog refusals before the platform refusal; no estate files or
        // keys are touched. A typed "yes" cannot replace owner authentication.
        let catalog = try EstateOpen.catalog(selecting: nil)
        _ = try Self.refuseUndeletable(name: name, catalog: catalog)
        throw DbRefusal("`db delete` requires owner authentication, which is unavailable on this platform; nothing was deleted.")
        #endif
    }
}
