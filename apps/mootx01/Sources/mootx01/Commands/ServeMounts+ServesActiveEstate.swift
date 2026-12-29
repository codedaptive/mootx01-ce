// ServeMounts+ServesActiveEstate.swift
//
// Whether a serve is a serve of the install's active estate, the one whose recorded mounts
// it applies (docs/reference/MOOTX01_CLI_SPEC.md § 5.17). The Rust twin is
// `serves_active_estate` in `apps/mootx01/rust/src/commands/serves_active_estate.rs`, with
// the same rule.

#if os(macOS)
import GeniusLocusKit

extension ServeMounts {

    /// Whether the estate `--db` selected is the install catalog's active estate.
    ///
    /// The comparison is by record, not by how `--db` spelled it. The catalog's selection
    /// already resolves a path whose canonical `<dir>/<name>/` is a registered estate's
    /// directory to that registered record, so `--db <active name>` and
    /// `--db <path of the active estate>` both select the active record and answer true.
    /// Another registered estate, or a transient path that is no registered estate's
    /// directory, selects a different record and answers false.
    ///
    /// - Parameters:
    ///   - selected: The served estate: the active record of the catalog `--db` selected.
    ///   - install: The install catalog, read without a selection.
    /// - Returns: True when `selected` is `install.active`.
    static func servesActiveEstate(selected: EstateRecord, install: EstateCatalog) -> Bool {
        selected == install.active
    }
}

#endif
