// ServeMounts+Plan.swift
//
// ServeMounts.plan: the mount set built and checked before anything opens.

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
    // MARK: - The plan

    /// Build the set of estates a serve mounts and check each before anything opens.
    ///
    /// The install catalog is the one every name resolves against. A serve selected with
    /// `--db` has a different catalog (the selected estate moved to the front, or a
    /// transient record attached), so the install catalog is opened separately then; a
    /// transient estate attached with `--db` is therefore never a mount.
    ///
    /// - Parameters:
    ///   - catalog: The catalog the serve selected with `--db`; its active estate is the
    ///     served estate.
    ///   - db: The `--db` value, nil when absent.
    ///   - flagged: The `--mount` values, in argv order, as given; each is resolved to its
    ///     registered name (`mountName`) before the set is built.
    ///   - inMemory: `--in-memory` is set.
    ///   - http: The resident transport is HTTP.
    ///   - frozen: The frozen posture is on.
    /// - Returns: The mounts to open, in set order, each past its checks and marked recorded
    ///   or not.
    /// - Throws: `ExitCode.failure` after logging the refusal, only when `--db` is set, a
    ///   `--mount` value is given, and the install catalog cannot be read.
    static func plan(
        selected catalog: EstateCatalog,
        db: String?,
        flagged: [String],
        inMemory: Bool,
        http: Bool,
        frozen: Bool
    ) throws -> [Planned] {
        // A stdio or frozen serve mounts nothing, and its recorded mounts are ignored
        // without a notice. The refusals for `--mount` on such a serve come earlier.
        guard http, !frozen else { return [] }

        // From here on a `--mount` value is the registered name refusal 3 resolved it to: a
        // raw `alpha/` would miss the exact record lookup and escape the served-name drop.
        let flagged = flagged.map(mountName)

        let install: EstateCatalog
        if db == nil {
            install = catalog
        } else {
            do {
                install = try EstateOpen.catalog(selecting: nil)
            } catch {
                // Without a readable install catalog there are no recorded mounts to
                // apply or to name. A `--mount` value cannot be resolved without it.
                guard flagged.isEmpty else {
                    Logging.stderr.log("mootx01 serve fatal: \(error)")
                    throw ExitCode.failure
                }
                return []
            }
        }

        let served = catalog.active
        // Recorded mounts belong to the install's active estate served from disk: selected
        // by name or by its path, not another estate or a transient path, not `--in-memory`.
        let servesActiveOnDisk = !inMemory && servesActiveEstate(selected: served, install: install)
        let recorded = install.mounted

        let mountNames = names(
            activeName: install.active.name, recordedMounted: recorded,
            servedName: served.name, servesActiveOnDisk: servesActiveOnDisk,
            http: http, frozen: frozen, flagged: flagged)
        if recordedNotApplied(
            activeName: install.active.name, recordedMounted: recorded,
            servedName: served.name, servesActiveOnDisk: servesActiveOnDisk,
            http: http, frozen: frozen) {
            Logging.stderr.log(recordedNotAppliedNotice(servedName: served.name))
        }

        // The recorded mounts this serve applies, by the rule `names` uses to put them in the
        // set. A mount whose name is here is recorded, whether or not `--mount` names it too.
        let appliedRecorded = servesActiveOnDisk
            ? recordedNames(recordedMounted: recorded, activeName: install.active.name)
            : []

        var planned: [Planned] = []
        for name in mountNames {
            let isRecorded = appliedRecorded.contains(name)
            let isFlagged = flagged.contains(name)
            // Every `--mount` value is here as the registered name refusal 3 accepted
            // (`mountName`), so a name without a record is a recorded mount whose estate the
            // catalog no longer registers. Its line has no hint: `db unmount` refuses a name
            // the catalog does not register. No serve reaches this today, because
            // `EstateCatalog.load` refuses a mounted name that is not registered.
            guard let record = install.record(named: name) else {
                // No record, so no path of the mount's own; its typed message prints none.
                reportSkipped(
                    name: name, reason: unregisteredReason(name: name), hint: .none, privatePaths: [])
                continue
            }
            let mount = Planned(record: record, recorded: isRecorded, flagged: isFlagged)
            if let reason = checkMounted(mount) {
                reportSkipped(
                    name: name, reason: reason, hint: SkipHint(recorded: isRecorded, flagged: isFlagged),
                    privatePaths: privatePaths(of: record))
                continue
            }
            planned.append(mount)
        }

        return planned
    }
}

#endif
