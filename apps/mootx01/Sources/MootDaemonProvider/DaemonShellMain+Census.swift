import Foundation
import MootProductIdentity
#if canImport(Security)
import Security
#endif

extension DaemonShellMain {

    // MARK: - Census mode (read-only, file level)

    /// The read-only census mode: observe, judge conservatively, report
    /// classifications. Zero writes, zero SQL, zero Keychain calls.
    static func runCensus() -> (code: Int32, output: String) {
        let home = FileManager.default.homeDirectoryForCurrentUser
        let support = home
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("Application Support", isDirectory: true)

        // Receipt lineage: a COMMITTED receipt names the class it migrated
        // from and the digest it migrated. Read it (read-only, fail-closed —
        // an unreadable receipt yields no lineage rather than a guess) so the
        // judge's already-converged and diverged-from-receipt dispositions are
        // reachable in production rather than only in tests.
        var committedReceipt: MigrationReceipt?
        #if canImport(Security)
        if let identity = try? SecCodeEntitlementReadback().processIdentity(),
           let eligibility = try? ProviderEligibilityJudge.judge(identity),
           let layout = try? ProviderRootLayout.resolve(
               resolver: AppGroupRootResolver(),
               groupIdentifier: eligibility.appGroupIdentifier
           ),
           let receipt = try? MigrationReceiptStore(fileURL: layout.migrationReceiptFile).load(),
           receipt.state == .committed {
            committedReceipt = receipt
        }
        #endif

        var candidateRecords: [CensusCandidateRecord] = []
        var reported: [[String: Any]] = []
        for (candidateClass, mainURL) in legacyCandidateLocations(home: home) {
            // Key custody is NOT probed in census mode: a probe needs the
            // signed Keychain entitlement surface and census must never turn
            // an entitlement fault into a decision — reported honestly as
            // not-probed (the judge does not consume key reachability).
            var record = DefaultEstateCensus.observeFileLevel(
                candidateClass: candidateClass,
                mainURL: mainURL,
                keyReachability: .notProbed,
                receiptCoverage: .none
            )
            // Coverage applies ONLY to the class the receipt actually names,
            // and the digest decides unchanged vs changed.
            if let receipt = committedReceipt, receipt.sourceClass == candidateClass,
               case .present(_, _, _, _, let digest) = record.main {
                record = CensusCandidateRecord(
                    candidateClass: record.candidateClass,
                    main: record.main, wal: record.wal,
                    encryption: record.encryption,
                    keyReachability: record.keyReachability,
                    identity: record.identity,
                    receiptCoverage: digest == receipt.sourceDigestHex
                        ? .coveredUnchanged : .coveredChanged
                )
            }
            candidateRecords.append(record)
            reported.append(Self.reportEntry(for: record))
        }

        // The canonical location resolves through the shell's OWN signed
        // eligibility; an ineligible or unresolvable shell reports the
        // canonical tier unobservable rather than guessing.
        var canonicalRecord: CensusCandidateRecord?
        var canonicalObservable = false
        #if canImport(Security)
        if let identity = try? SecCodeEntitlementReadback().processIdentity(),
           let eligibility = try? ProviderEligibilityJudge.judge(identity),
           let container = AppGroupRootResolver().containerURL(
               forSecurityApplicationGroupIdentifier: eligibility.appGroupIdentifier
           ) {
            // The canonical estate is the app family's catalog default record:
            // the group container is that family's home
            // (DECISION_INSTALL_TAKEOVER_2026-09-08), and a fresh catalog
            // places its default estate at databases/default/. The names come
            // from MootProductIdentity, the same constants the catalog spells.
            let canonicalURL = MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory: container)
                .appendingPathComponent(MootProductIdentity.Storage.databasesFolder, isDirectory: true)
                .appendingPathComponent(MootProductIdentity.Storage.defaultEstateName, isDirectory: true)
                .appendingPathComponent(MootProductIdentity.Storage.estateDatabaseFile, isDirectory: false)
            canonicalRecord = DefaultEstateCensus.observeFileLevel(
                candidateClass: .canonical,
                mainURL: canonicalURL,
                keyReachability: .notProbed,
                receiptCoverage: .none
            )
            canonicalObservable = true
        }
        #endif

        let siblings = siblingNames(
            dataDirectory: support.appendingPathComponent(MootProductIdentity.Storage.applicationSupportFolder, isDirectory: true)
        ) + siblingNames(
            dataDirectory: support.appendingPathComponent("ai.mootx01.ce", isDirectory: true)
        )

        var object: [String: Any] = [
            "mode": "census",
            "moduleDigest": ProviderSelfReport.moduleDigest(),
            "candidates": reported,
            "siblings": siblings.sorted(),
            "canonicalObservable": canonicalObservable,
        ]
        if canonicalObservable {
            let disposition = DefaultEstateCensus.judge(CensusObservation(
                candidates: candidateRecords,
                canonical: canonicalRecord,
                siblings: siblings
            ))
            object["disposition"] = disposition.wireEncoding
            if let canonicalRecord {
                object["canonical"] = Self.reportEntry(for: canonicalRecord)
            }
        } else {
            // Without the canonical tier no disposition can be honest: the
            // judge would be electing against an unobserved canonical.
            object["disposition"] = "canonical-unobservable"
        }
        guard let data = try? JSONSerialization.data(withJSONObject: object, options: [.sortedKeys, .withoutEscapingSlashes]) else {
            return (ExitCode.failure.rawValue, #"{"mode":"census","outcome":"report-encoding-failed"}"#)
        }
        return (ExitCode.success.rawValue, String(decoding: data, as: UTF8.self))
    }
}
