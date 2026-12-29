// ServeMounts.swift
//
// `mootx01 serve --mount`: the estates a resident serves beside the one it was
// started on. Spec: docs/reference/MOOTX01_CLI_SPEC.md § 5.17. The Rust twin is
// `serve_mount_names` and its neighbours in `apps/mootx01/rust/src/commands/serve/`.
//
// `ServeMounts` holds the parts that are not the served estate's own open. This file holds
// the mount set; the other parts are in the `ServeMounts+<Part>.swift` files beside it:
//   - the mount set, a pure function of plain values (`names`, `recordedNotApplied`);
//   - the refusal, skip and notice texts (`+Texts`, `+SkipHint`, `+SkipReport`);
//   - the per-mount checks that run before anything opens (`checkName`, `checkMounted`; `+Checks`);
//   - the per-mount posture resolve (`prepare`; `+Prepare`) and the opens (`openAll`, `open`;
//     `+OpenAll`, `+OpenStorageAndWire`); `openAll`
//     skips a repeat of a served estate (`HeldEstates`) before its open, and the opens go
//     through the same per-estate steps as the served estate
//     (`ServeCommand.resolveAtRestPosture`, `ServeCommand.mintNewEstateDatabase`,
//     `ServeCommand.openSQLiteStorage`,
//     `ServeCommand.requireCurrentEstateFormat` and `ServeCommand.openAndWire`); each
//     mount's format stamp is checked right after its own raw open.
//
// `serve` only reads the install catalog. It never writes the mounted list; `db mount`
// and `db unmount` do.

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

/// The mounted-estate rules of `mootx01 serve`.
enum ServeMounts {

    // MARK: - The mount set (pure)

    /// The recorded mounts: the catalog's mounted list without the active estate.
    ///
    /// The catalog's `mounted` list carries the active estate first because it is always
    /// mounted. It is the served estate of an ordinary serve, so it is never a mount.
    ///
    /// - Parameters:
    ///   - recordedMounted: The install catalog's mounted names; the active one may be included.
    ///   - activeName: The install catalog's active (index zero) estate.
    /// - Returns: The recorded names in mount order, the active estate left out.
    static func recordedNames(recordedMounted: [String], activeName: String) -> [String] {
        recordedMounted.filter { $0 != activeName }
    }

    /// The estates a serve mounts beside the one it serves, in set order.
    ///
    /// The set is the recorded mounts when this serve applies them, then the `--mount`
    /// names in argv order. A name is kept at its first occurrence, and the served
    /// estate's own name is dropped: an estate is served once. Recorded mounts apply
    /// only when the serve is on the active estate on disk (no `--db`, or a `--db` name or
    /// path that selects the active estate, and not `--in-memory`). A `--db` that selects
    /// another estate or a transient path does not apply them. A stdio or frozen serve
    /// mounts nothing, and recorded mounts are ignored without a notice.
    ///
    /// Pure and deterministic: it reads no catalog, no environment and no clock.
    ///
    /// - Parameters:
    ///   - activeName: The install catalog's active (index zero) estate.
    ///   - recordedMounted: The install catalog's mounted names; the active one may be included.
    ///   - servedName: The estate this serve opens.
    ///   - servesActiveOnDisk: True when the served estate is the install catalog's active
    ///     estate on disk: `--db` absent or selecting the active estate by name or path, and
    ///     not `--in-memory`.
    ///   - http: The resident transport is HTTP.
    ///   - frozen: The frozen posture is on (`--frozen` or `MOOTX01_FROZEN=1`).
    ///   - flagged: The registered names the `--mount` values resolved to (`mountName`), in
    ///     argv order. A raw value such as `alpha/` is never compared here.
    /// - Returns: The names to mount, in order, without duplicates and without `servedName`.
    static func names(
        activeName: String,
        recordedMounted: [String],
        servedName: String,
        servesActiveOnDisk: Bool,
        http: Bool,
        frozen: Bool,
        flagged: [String]
    ) -> [String] {
        guard http, !frozen else { return [] }
        var ordered: [String] = []
        if servesActiveOnDisk {
            ordered += recordedNames(recordedMounted: recordedMounted, activeName: activeName)
        }
        ordered += flagged
        var set: [String] = []
        for name in ordered where name != servedName && !set.contains(name) {
            set.append(name)
        }
        return set
    }

    /// Whether an HTTP, non-frozen serve names recorded mounts that it does not apply:
    /// `--db` selects another estate or a transient path, or `--in-memory` is set. The
    /// caller prints `recordedNotAppliedNotice` once when this is true. A recorded mount
    /// that is the served estate itself does not count: it is already served.
    ///
    /// Pure, like `names`; the parameters mean the same.
    static func recordedNotApplied(
        activeName: String,
        recordedMounted: [String],
        servedName: String,
        servesActiveOnDisk: Bool,
        http: Bool,
        frozen: Bool
    ) -> Bool {
        http && !frozen && !servesActiveOnDisk
            && recordedNames(recordedMounted: recordedMounted, activeName: activeName)
                .contains { $0 != servedName }
    }
}

#endif
