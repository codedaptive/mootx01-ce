// ServeMounts+Checks.swift
//
// The per-mount checks that run before anything opens, and a mount's runtime provenance.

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
    // MARK: - Checks before anything opens

    /// Refusal 3 for one `--mount` value: it must be a registered name of the install
    /// catalog. The install catalog is consulted whatever `--db` selects, so a transient
    /// estate attached with `--db` is never a mount. A path selector is refused as a
    /// path; a value that does not parse as a name, or that the catalog does not
    /// register, is refused as unregistered.
    ///
    /// - Parameters:
    ///   - install: The install catalog, opened with no `--db`.
    ///   - value: One `--mount` value.
    /// - Returns: The refusal line, or nil when the value names a registered estate.
    static func checkName(install: EstateCatalog, value: String) -> String? {
        guard let selector = try? EstateCatalog.EstateSelector(value) else {
            return unregisteredRefusal(name: value)
        }
        if selector.path != nil {
            return selectorRefusal(value: value)
        }
        if install.record(named: selector.name) == nil {
            return unregisteredRefusal(name: selector.name)
        }
        return nil
    }

    /// The registered name a `--mount` value names: the name `EstateCatalog.EstateSelector`
    /// parses from it (`~` expanded, one trailing `/` dropped), so `alpha/` is `alpha`. Refusal
    /// 3 (`checkName`) accepts a value only when that parse has no path and its name is
    /// registered, so every value that reaches the plan resolves here to the registered name
    /// refusal 3 accepted. The set, each mount's provenance and its record lookup all use this
    /// name and never the raw value. A value that does not parse is returned unchanged;
    /// refusal 3 stops the serve on it before the plan runs.
    ///
    /// - Parameter value: One `--mount` value, as given.
    /// - Returns: The name the value resolves to.
    static func mountName(_ value: String) -> String {
        (try? EstateCatalog.EstateSelector(value))?.name ?? value
    }

    /// The applied origin a mount hands to resident admission, or nil when none is given.
    /// The first raw argument resolving to the name keeps its original 1-based position,
    /// including arguments the mount set drops as duplicates or as the served estate.
    ///
    /// - Parameters:
    ///   - name: The mount's normalized registered name.
    ///   - recorded: Whether this serve applies the recorded mount (`Planned.recorded`).
    ///   - rawArguments: The original `--mount` values, in argv order.
    static func runtimeProvenance(name: String, recorded: Bool, rawArguments: [String]) -> MountProvenance? {
        guard let index = rawArguments.firstIndex(where: { mountName($0) == name }) else {
            return recorded ? .recorded(name: name) : nil
        }
        return recorded
            ? .recordedAndCommandLine(name: name, argument: rawArguments[index], position: index + 1)
            : .commandLine(argument: rawArguments[index], position: index + 1)
    }

    static func checkMounted(_ mount: Planned) -> String? {
        let record = mount.record
        var isDirectory: ObjCBool = false
        guard FileManager.default.fileExists(atPath: record.directory.path, isDirectory: &isDirectory),
              isDirectory.boolValue else {
            return missingEstateReason(directory: record.directory)
        }
        if ServeCommand.liveResident(pidURL: record.pidURL) != nil {
            return liveResidentReason
        }
        return nil
    }
}

#endif
