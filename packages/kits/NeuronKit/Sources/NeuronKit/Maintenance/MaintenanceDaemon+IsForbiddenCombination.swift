// MaintenanceDaemon+IsForbiddenCombination.swift
//
// The invariant I-3 predicate the maintenance daemon's forbidden-combination
// scan (MaintenanceDaemon.swift, step 1) applies to each live Cluster-A
// drawer. It stays in the actor's layer, not in the pure
// `MaintenanceDecision` core, because it reads the substrate `Drawer` type.

import Foundation
import GeniusLocusKit
import SubstrateTypes

extension MaintenanceDaemon {
    /// Invariant I-3: a drawer may not be both secret and publicly
    /// exportable. Reads the two adjective-bitmap accessors (computed,
    /// no Bool stored property); a row failing I-3 is a discipline
    /// violation the daemon proposes for remediation.
    ///
    /// Kept apart from the substrate's check: this copy decodes undeclared
    /// sensitivity raws downward as secret (NEURONKIT_SPEC:1122), the
    /// substrate refuses only raw 48 with exportability 32, and small-files
    /// rule 6 keeps similar functions separate until they converge.
    ///
    /// The Rust twin in `estate_maintenance_reader/is_forbidden_combination.rs`
    /// uses the same downward decode, so both ports flag the same rows. An
    /// undeclared exportability raw reads as `.private_` and is not flagged.
    static func isForbiddenCombination(_ drawer: Drawer) -> Bool {
        drawer.adjectiveSensitivity == .secret && drawer.exportability == .public_
    }
}
