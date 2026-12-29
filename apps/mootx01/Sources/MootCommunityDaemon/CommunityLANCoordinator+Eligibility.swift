// CommunityLANCoordinator+Eligibility.swift
// The lan_refresh_eligibility endpoint and the eligibility engine.
//
// ELIGIBILITY ENGINE
// ────────────────────────────────────────────────────────────────────────────
// A record from the capture ledger is LAN-addressable iff ALL hold:
//   1. sensitivity ∈ {normal, elevated}  ("below restricted")
//   2. exportEligible == true
//   3. lanEligible == true
//
// The engine reads the ledger file at call time (not cached in-process), so
// eligibility changes made via lan_refresh_eligibility take effect on the LIVE
// server immediately — no restart required.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import LoopbackHTTP
import Synchronization
import ServingLib

#if canImport(Glibc)
import Glibc
#else
import Darwin
#endif

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.LAN")

extension CommunityLANCoordinator {
    // MARK: - Endpoint: moot_community_lan_refresh_eligibility
    public func refreshEligibility() async -> JSONValue {
        // Return the distinguishable refusal code when a policy gate forbids refresh.
        if policyForbidsRefresh {
            return LANEligibilityOutcome.refused(reason: "lan-policy-forbidden").toJSONValue()
        }

        let (eligible, ineligible) = computeEligibilityCounts()
        log.debug("lan_refresh_eligibility: eligible=\(eligible) ineligible=\(ineligible)")
        return LANEligibilityOutcome.updated(
            eligibleCount: eligible,
            ineligibleCount: ineligible
        ).toJSONValue()
    }

    // MARK: - Eligibility engine

    /// Compute eligibility counts from the capture ledger file.
    ///
    /// Reads `capture-ledger.json` from the layout directory (the same file
    /// `CommunityCaptureCoordinator` writes to). If the file is absent or
    /// unparseable, returns (0, 0) — fail-safe, no crash.
    ///
    /// A record is ELIGIBLE iff ALL hold:
    ///   - sensitivity ∈ {"normal", "elevated"}   (below restricted)
    ///   - exportEligible == true
    ///   - lanEligible    == true
    ///
    /// All other records are INELIGIBLE.
    func computeEligibilityCounts() -> (eligible: Int, ineligible: Int) {
        guard let data = try? Data(contentsOf: ledgerURL),
              let ledger = try? JSONDecoder().decode([String: LANLedgerEntry].self, from: data) else {
            // Ledger absent or corrupt — zero counts (no records to serve or exclude).
            return (0, 0)
        }
        var eligible = 0
        var ineligible = 0
        for entry in ledger.values {
            if isLANEligible(entry) {
                eligible += 1
            } else {
                ineligible += 1
            }
        }
        return (eligible, ineligible)
    }

    /// True iff this ledger entry meets all three LAN eligibility criteria.
    private func isLANEligible(_ entry: LANLedgerEntry) -> Bool {
        // Criterion 1: sensitivity below restricted (normal or elevated only).
        let sensitivityOK = entry.sensitivity == "normal" || entry.sensitivity == "elevated"
        // Criterion 2: export-eligible flag set.
        let exportOK = entry.exportEligible
        // Criterion 3: LAN-eligible flag set.
        let lanOK = entry.lanEligible
        return sensitivityOK && exportOK && lanOK
    }
}
