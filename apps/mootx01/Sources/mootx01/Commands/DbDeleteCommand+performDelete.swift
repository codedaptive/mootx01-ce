// DbDeleteCommand+performDelete.swift
//
// The `db delete` sequence on macOS: refusals, owner authentication, typed
// confirmation, identity-key and db-key disposal, removal.
// Over 150 lines: one function (155 with its doc) kept whole (no-logic-change rule).

import ArgumentParser
import Foundation
import GeniusLocusKit
import MootInstallerCore
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif
#if os(macOS)
import AriaMCP   // SensitivityTier, for the delete's owner authentication
#endif

#if os(macOS)
extension DbDeleteCommand {
    /// Delete `name` from `catalog`: cheap refusals first, then owner
    /// authentication, typed confirmation, directory and live-resident checks.
    /// Read the estate UUID without contacting the identity-key store, then dispose of its
    /// Keychain identity key before removing anything (R-217). An unreadable UUID
    /// warns and skips identity-key disposal; a warning-write or identity-key disposal
    /// error fails with the files, directory and record intact for an authenticated rerun.
    /// Remove the directory's entries, re-list immediately before disposing of the
    /// Keychain db key, remove the empty directory, then remove the catalog record
    /// and report "Estate '<name>' deleted.". A remaining entry or non-ENOENT re-list
    /// failure keeps the db key, remaining files, directory and record. A db-key
    /// disposal failure keeps the emptied directory and record for an authenticated
    /// rerun. A missing directory is refused before any removal or key disposal.
    ///
    /// The authentication runs after the cheap refusals (unknown, default,
    /// active, mounted) so the owner is never prompted for a delete that cannot
    /// happen, and before the typed confirmation and any removal so nothing
    /// is touched without it.
    ///
    /// - Parameters:
    ///   - name: The registered estate to delete.
    ///   - yes: Skip the typed confirmation. Never skips `authority`.
    ///   - authority: Attests the owner. Production passes
    ///     `LocalAuthenticationAuthority`; tests pass a stub.
    ///   - confirm: Asks for the typed confirmation, given the estate's
    ///     record (its name and directory); returns `true` only on an
    ///     explicit "yes".
    ///   - disposeKey: Disposes the key at the record's database URL after a re-list
    ///     finds no entries (ENOENT counts as empty); any returned errors fail the
    ///     delete and keep the emptied directory and the record.
    ///   - readEstateID: Reads the UUID through GeniusLocusKit without contacting
    ///     the identity-key store, closing the estate before returning. A read
    ///     failure warns and continues without disposing of the identity key.
    ///   - disposeIdentityKey: Deletes the UUID's Keychain identity key before any
    ///     removal. A missing item succeeds; an error fails with nothing removed.
    ///   - catalog: The catalog holding the estate's record.
    ///   - report: Receives each line the delete writes to stdout. Production
    ///     prints it; tests capture it.
    ///   - warn: Receives the unreadable-UUID warning. Production writes to stderr;
    ///     a write error fails the delete before any removal. Tests capture or throw.
    ///   - removeEntry: Removes each listed entry after identity-key disposal and
    ///     before the re-check and db-key disposal. Defaults to FileManager removal,
    ///     which unlinks symbolic links without following them and recursively
    ///     removes subdirectories.
    ///   - liveResident: Reads the standardized estate marker path after the directory
    ///     checks; returns the live resident, if any, before the estate-ID read or removal.
    /// - Throws: `DbFailure` for failed warning writes, identity-key disposal, entry removal, a
    ///   non-empty directory or failed re-list before db-key disposal, db-key
    ///   disposal or empty-directory removal;
    ///   `ExitCode.failure` when authentication is declined or fails;
    ///   `DbRefusal` when the estate is unknown, is `default`, is the active estate,
    ///   is mounted, its directory is a link, not a directory or cannot be inspected,
    ///   or its marker names a live resident;
    ///   any containment-check or catalog error.
    static func performDelete(
        name: String,
        yes: Bool,
        authority: any UnlockAuthority,
        confirm: (EstateRecord) -> Bool,
        disposeKey: (URL) -> [any Error],
        readEstateID: (EstateRecord) async throws -> UUID,
        disposeIdentityKey: (UUID) throws -> Void,
        catalog: inout EstateCatalog,
        report: (String) -> Void = { print($0) },
        warn: (String) throws -> Void = { message in
            let text = message + "\n"
            guard Mootx01Output.standardError(text, unbound: { fputs(text, stderr) != EOF }) else {
                let code = errno
                throw DbFailure(String(cString: strerror(code)))
            }
        },
        removeEntry: (URL) throws -> Void = { try FileManager.default.removeItem(at: $0) },
        liveResident: (URL) -> ResidentMarker? = { ServeCommand.liveResident(pidURL: $0) }
    ) async throws {
        let record = try Self.refuseUndeletable(name: name, catalog: catalog)

        // Owner authentication. `.secret` is the highest sensitivity tier:
        // deleting an estate destroys data of every tier it holds.
        let approved: Bool
        do {
            approved = try await authority.requestApproval(
                tier: .secret,
                reason: "Delete estate '\(name)' and all its data. This is irreversible.")
        } catch {
            let text = "mootx01 db delete: \(error.localizedDescription); estate '\(name)' was not deleted.\n"
            Mootx01Output.standardError(text) { fputs(text, stderr) != EOF }
            throw ExitCode.failure
        }
        guard approved else {
            let text = "mootx01 db delete: authentication cancelled; estate '\(name)' was not deleted.\n"
            Mootx01Output.standardError(text) { fputs(text, stderr) != EOF }
            throw ExitCode.failure
        }

        if !yes {
            guard confirm(record) else {
                report("Aborted.")
                return
            }
        }

        // Share the directory check with minted-key create cleanup, adding only
        // delete's command framing. GLK's verifyFilesStayInside remains a backstop.
        do {
            try refuseUnlessEstateDirectory(record.directory)
        } catch let refusal as EstateDirectoryRefusal {
            throw DbRefusal("cannot delete estate '\(name)': \(refusal)")
        }
        try EstateCatalog.verifyFilesStayInside(record)
        if let marker = liveResident(record.pidURL.standardizedFileURL) {
            throw DbRefusal("cannot delete estate '\(name)': mootx01 process \(marker.pid) is serving it; stop that process and rerun; nothing was removed")
        }

        let estateID: UUID?
        do {
            estateID = try await readEstateID(record)
        } catch {
            do {
                try warn("warning: could not read the identity of estate '\(name)': \(String(describing: error)); its signing key, if it has one, is left in the Keychain")
            } catch {
                throw DbFailure("could not report that the identity of estate '\(name)' could not be read: \(String(describing: error))")
            }
            estateID = nil
        }
        if let estateID {
            do {
                try disposeIdentityKey(estateID)
            } catch {
                throw DbFailure("could not remove Keychain key for estate '\(name)': \(String(describing: error)). The catalog record is kept; rerun `mootx01 db delete \(name)` to finish the removal.")
            }
        }

        // Keep the db key until all entries are gone, and keep the emptied directory
        // and the record until disposal succeeds so a rerun can finish by name.
        do {
            try removeEstateEntries(record.directory, removeEntry: removeEntry)
            try refuseUnlessKeyDirectoryIsEmpty(record)
        } catch {
            throw DbFailure("cannot delete estate '\(name)': \(error)")
        }

        // Keyed by the estate file path the openers used.
        let disposalErrors = disposeKey(record.databaseURL)
        if !disposalErrors.isEmpty {
            let remaining = disposalErrors.map { String(describing: $0) }.joined(separator: "; ")
            throw DbFailure("could not remove Keychain key for estate '\(name)': \(remaining). The catalog record is kept; rerun `mootx01 db delete \(name)` to finish the removal.")
        }

        do {
            try removeEmptyEstateDirectory(record.directory)
        } catch {
            throw DbFailure("cannot delete estate '\(name)': \(error)")
        }
        try catalog.remove(name: name)
        report("Estate '\(name)' deleted.")
    }
}
#endif
