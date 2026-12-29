// ServeMounts+Texts.swift
//
// The serve --mount refusal and notice texts, the skip line, and a mount's private paths.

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
    // MARK: - Texts

    /// Refusal 1: `--mount` under the frozen posture. The frozen refusal is named first,
    /// so it also wins over the no-HTTP refusal and over the frozen-with-HTTP refusal.
    static let frozenRefusal =
        "mootx01 serve fatal: --mount cannot be combined with --frozen / MOOTX01_FROZEN=1 \u{2014} a frozen serve mounts only the default estate."

    /// Refusal 2: `--mount` without the HTTP transport. A stdio serve has no resident to
    /// mount beside.
    static let stdioRefusal =
        "mootx01 serve fatal: --mount needs the resident daemon (--http / MOOTX01_HTTP_PORT); a stdio serve opens only the default estate."

    /// The notice for recorded mounts a serve does not apply. The wording is fixed and
    /// byte-identical in both ports.
    ///
    /// - Parameter servedName: The estate this serve opens.
    static func recordedNotAppliedNotice(servedName: String) -> String {
        "mootx01 serve: recorded mounts not applied: serving '\(servedName)', not the active estate"
    }

    /// Refusal 3, a `<dir>/<name>` selector where a registered name belongs.
    static func selectorRefusal(value: String) -> String {
        "mootx01 serve fatal: `--mount` takes a registered name: '\(value)'."
    }

    /// Refusal 3, a name the install catalog does not register.
    static func unregisteredRefusal(name: String) -> String {
        "mootx01 serve fatal: no estate named '\(name)' is registered. Run `mootx01 db list`."
    }

    /// The line a mount that fails a pre-open check or its open is reported with (R-301).
    /// Those skip sites pass their typed message and hint through `reportSkipped`, so a
    /// reword is one edit. The mount is not mounted and nothing more is
    /// written for it; the serve carries on with the served estate and every mount that did
    /// open, and its exit status does not change.
    ///
    /// With a hint the line is `…skipped: <reason>; <hint>.`; without one it ends with the
    /// typed message and a period, with no recovery clause, as the Rust port's line for a
    /// pre-encryption orphan mount does.
    ///
    /// - Parameters:
    ///   - name: The mount's registered name.
    ///   - reason: The typed message: one of the `…Reason` texts below.
    ///   - hint: The recovery clause that ends the line.
    static func skippedLine(name: String, reason: String, hint: SkipHint) -> String {
        let head = "mootx01 serve: mount '\(name)' skipped: \(reason)"
        switch hint {
        case .unmount: return "\(head); run `mootx01 db unmount \(name)`."
        case .dropArgument: return "\(head); remove `--mount \(name)` from the command."
        case .unmountAndDropArgument:
            return "\(head); run `mootx01 db unmount \(name)` and remove `--mount \(name)` from the command."
        case .none: return "\(head)."
        }
    }

    /// The paths of a mount's own files that a skip line can print: its database path and its
    /// directory (`publicLogText` replaces them, longest first, before its word pass). A
    /// directory reached through a symbolic link can also be printed under its resolved
    /// spelling, so each path's `resolvingSymlinksInPath()` form follows when it differs. An
    /// empty or repeated spelling is left out.
    ///
    /// - Parameter record: The mount's catalog record.
    /// - Returns: The database path and the directory path as the typed messages print them,
    ///   then each one's resolved spelling where it is another.
    static func privatePaths(of record: EstateRecord) -> [String] {
        let written = [record.databaseURL, record.directory]
        var paths: [String] = []
        for path in (written + written.map { $0.resolvingSymlinksInPath() }).map(\.path)
        where !path.isEmpty && !paths.contains(path) {
            paths.append(path)
        }
        return paths
    }
}

#endif
