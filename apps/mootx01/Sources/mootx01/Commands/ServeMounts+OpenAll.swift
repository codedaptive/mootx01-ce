// ServeMounts+OpenAll.swift
//
// The mount opens: openAll over the set and open for one mount.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import MootProductIdentity
import PersistenceKit
import os

extension ServeMounts {
    /// Open every mount that passed its checks into the shared kit, one by one in set order,
    /// after the served estate is open. An estate is served once: a mount whose directory or
    /// database file repeats the served estate's or an opened mount's (`HeldEstates`) is
    /// skipped before its open, so no mount's open opens or reads a file this process
    /// already holds.
    /// Each remaining mount's own checks run inside its own `open`: the format stamp right
    /// after its own raw open, and the kit's refusal of an estate UUID it already holds (a
    /// byte copy) at its open. A mount whose open throws is skipped and is not held, so a
    /// later mount naming its files gets its own open. Every skip is reported
    /// (`reportSkipped`), and the serve carries on with the mounts that opened. A failed mount
    /// does not close the others.
    ///
    /// - Parameters:
    ///   - mounts: The mounts, each with its resolved posture, in set order.
    ///   - kit: The kit the served estate is open in.
    ///   - owner: The owner credentials the served estate opened with.
    ///   - residency: The residency the serve resolved from `MOOTX01_RESIDENCY`.
    ///   - port: The resident port; the marker each mount's host writes names it.
    ///   - served: The served estate's record, held before any mount; nil when the served
    ///     estate is not on disk.
    ///   - servedEstateUUID: The served estate's UUID.
    ///   - now: The instant a new mount's `Estate.create` stamps; the serve reads it once at its start.
    ///   - rawArguments: The original `--mount` values, preserving runtime provenance and position.
    /// - Returns: The mounts that opened, in set order.
    static func openAll(
        _ mounts: [Prepared],
        kit: GeniusLocusKit,
        owner: OwnerCredentials,
        residency: ServeResidency,
        port: UInt16,
        served: EstateRecord?,
        servedEstateUUID: UUID,
        now: Date,
        rawArguments: [String] = []
    ) async -> [EstateMount] {
        var opened: [EstateMount] = []
        var held = HeldEstates()
        if let served { held.hold(served) }
        for prepared in mounts {
            let hint = SkipHint(recorded: prepared.recorded, flagged: prepared.flagged)
            if let reason = held.repeatReason(of: prepared.record) {
                reportSkipped(
                    name: prepared.record.name, reason: reason, hint: hint,
                    privatePaths: privatePaths(of: prepared.record))
                continue
            }
            do {
                opened.append(try await open(
                    prepared, kit: kit, owner: owner, residency: residency, port: port,
                    now: now, rawArguments: rawArguments))
                held.hold(prepared.record)
            } catch {
                reportSkipped(
                    name: prepared.record.name,
                    reason: openFailureReason(error: error, servedEstateUUID: servedEstateUUID),
                    hint: hint, privatePaths: privatePaths(of: prepared.record))
            }
        }
        return opened
    }

    /// Open one mount into the shared kit and describe it for the resident.
    ///
    /// The per-estate steps are the served estate's: the new-estate test and, for a new
    /// estate, its new-database token (both read right before the raw open), the storage, the
    /// format-stamp check of an existing estate, then the key store and the create-or-open
    /// and substore wiring (`ServeCommand.openAndWire`). A new estate is created, given the
    /// catalog's current layout and a manifest; an existing one is checked and opened as it
    /// is. A new estate whose file was filled before its token was read is refused
    /// (`ServeCommand.FirstRunDatabaseNotNew`) before the raw open. A non-current stamp refuses the mount after raw SQLite setup but
    /// before Estate.create, kit.open, PID-marker construction or any other estate write
    /// (`ServeCommand.EstateFormatRefusal`). Connection setup (directories, file attributes,
    /// WAL pragma) is outside that no-write guarantee. Whatever throws, the storage this
    /// call opened is closed before the error is rethrown, so a skipped mount holds no
    /// connection for the rest of the serve; then, when this open's own `Estate.create` made
    /// the database and it is still that file, the files this open created are removed
    /// (`removeFilesCreated`). The process-wide installs are not repeated: the encoder
    /// settings, the model directory resolver, the recall settings host and the runtime
    /// accounting come from the served estate alone. The derived-accelerator rebuild is the
    /// mount host's to launch.
    ///
    /// - Parameters:
    ///   - prepared: The mount, after `prepare`.
    ///   - kit: The kit the served estate is open in.
    ///   - owner: The owner credentials the served estate opened with.
    ///   - residency: The residency the serve resolved from `MOOTX01_RESIDENCY`.
    ///   - port: The resident port; the marker the host writes names it.
    ///   - now: The instant a new mount's `Estate.create` stamps.
    ///   - rawArguments: The original `--mount` values, preserving runtime provenance and position.
    /// - Returns: The mount, with the `estate.pid` marker its host owns and its applied provenance.
    /// - Throws: Whatever the mount's open throws, after conditional, best-effort cleanup
    ///   (`removeFilesCreated`, including its create-failure and check-to-unlink limits).
    static func open(
        _ prepared: Prepared,
        kit: GeniusLocusKit,
        owner: OwnerCredentials,
        residency: ServeResidency,
        port: UInt16,
        now: Date,
        rawArguments: [String] = []
    ) async throws -> EstateMount {
        // R-301: nothing is written for a failed mount. A first run writes the database (and
        // SQLite's sidecars) before `kit.open` can fail. Which of those files are there is
        // noted before anything opens, and the database's identity is read right after this
        // open's own `Estate.create` returns, so a failed open removes only files it created.
        let database = prepared.record.databaseURL
        let existedBefore = Set(databaseFiles(of: prepared.record).filter(fileIsPresent))
        var createdIdentity: FileIdentity?
        do {
            return try await openStorageAndWire(
                prepared, kit: kit, owner: owner, residency: residency, port: port,
                rawArguments: rawArguments, now: now, afterCreate: { createdIdentity = FileIdentity.of(database) })
        } catch {
            removeFilesCreated(
                by: prepared.record, existedBefore: existedBefore, createdIdentity: createdIdentity)
            throw error
        }
    }
}

#endif
