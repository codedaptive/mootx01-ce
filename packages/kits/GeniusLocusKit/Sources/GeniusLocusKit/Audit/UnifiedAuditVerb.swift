// UnifiedAuditVerb.swift

import Foundation
import MootProductIdentity
import SubstrateKernel
import OSLog
import SubstrateTypes

// MARK: - Verb

/// The nine cookbook verbs (§10) plus the two system verbs needed for
/// recovery and migration.
public enum UnifiedAuditVerb: String, Sendable, Codable, Hashable {
    case capture
    case recall
    case mutate
    case withdraw
    case expunge
    case reanchor
    case learn
    case propose
    case associate
    case migrate
    case dreamCompact

    // Grant-lifecycle verbs — issued and resolved by the federation
    // layer, not by the substrate's own mutation path. Custody mode 3
    // (decay-derived key) and mode 4 (physical decay) produce the two
    // decay verbs at end-of-window. The names are defined here so the
    // chain verifier and projection fold recognise these entry kinds.
    // See federation disclosure controls Appendix B.
    case grantIssued
    case grantRevoked
    case keyDecayed         // custody mode 3: Lagrange threshold crossed
    case physicalKeyDecayed // custody mode 4: SRAM cells decayed past threshold

    // Sensitivity unlock verbs.
    // Deliberately NOT the federation grantIssued/grantRevoked above —
    // those are reserved for the federation sharing feature (Appendix B)
    // and are a different concern (custody/decay, not a human approving
    // their OWN estate's restricted/secret tiers). Every sensitivity
    // grant, denial, and manual revocation gets one of these; there is
    // NO expiry verb — expiry is passive (the issued record carries its
    // own expiry timestamp in `afterValue`, so expiry is derivable from
    // the log without an expiry-time writer; out-of-band sensitivity grants).
    case sensitivityGrantIssued
    case sensitivityGrantDenied
    case sensitivityGrantRevoked
    case sensitivityReadUnderGrant
}
