// PermissionsWriterTests+Classification.swift
//
// classify's tiers and the permission entry prefix.
// Part of the PermissionsWriter tests; the suite is declared in PermissionsWriterTests.swift.

import Testing
import Foundation
import AriaMCP
@testable import MootInstallerCore

extension PermissionsWriterTests {

    // MARK: - Classification

    @Test("classify: reads, additive writes and five memory mutations allow, other mutations ask, destructive deny")
    func classifyTiers() {
        // Reads (diagnostics, listings, search/recall, lenses, journal read).
        #expect(PermissionsWriter.classify("moot_estate_ping") == .allow)
        #expect(PermissionsWriter.classify("moot_estate_status") == .allow)
        #expect(PermissionsWriter.classify("moot_drain_status") == .allow)
        #expect(PermissionsWriter.classify("moot_list_lenses") == .allow)
        #expect(PermissionsWriter.classify("moot_list_recipes") == .allow)
        #expect(PermissionsWriter.classify("moot_vault_status") == .allow)
        #expect(PermissionsWriter.classify("moot_vault_job") == .allow)
        #expect(PermissionsWriter.classify("moot_memory_search") == .allow, "a search is a read — must not ask")
        #expect(PermissionsWriter.classify("moot_memory_get") == .allow, "fetch-by-id is a read — must not ask")
        #expect(PermissionsWriter.classify("moot_recall_precise") == .allow)
        #expect(PermissionsWriter.classify("moot_recall_shaped") == .allow)
        #expect(PermissionsWriter.classify("moot_recall_distilled") == .allow)
        #expect(PermissionsWriter.classify("moot_fact_search") == .allow)
        #expect(PermissionsWriter.classify("moot_fact_timeline") == .allow)
        #expect(PermissionsWriter.classify("moot_connection_search") == .allow)
        #expect(PermissionsWriter.classify("moot_connection_map") == .allow)
        #expect(PermissionsWriter.classify("moot_connection_proposals") == .allow)
        #expect(PermissionsWriter.classify("moot_estate_map") == .allow)
        #expect(PermissionsWriter.classify("moot_read_journal") == .allow)
        #expect(PermissionsWriter.classify("moot_federated_recall") == .allow)
        #expect(PermissionsWriter.classify("moot_lens_keystones") == .allow, "every lens is a read")
        #expect(PermissionsWriter.classify("moot_lens_apriori") == .allow)
        // Migration candidate evaluation creates branches and captures corpus entries.
        #expect(PermissionsWriter.classify("moot_migration_run") == .ask)

        // Additive-unconfirmed writes: create new content, alter nothing existing.
        #expect(PermissionsWriter.classify("moot_file_memory") == .allow)
        #expect(PermissionsWriter.classify("moot_file_fact") == .allow)
        #expect(PermissionsWriter.classify("moot_write_journal") == .allow)
        #expect(PermissionsWriter.classify("moot_link_memories") == .allow)

        for tool in [
            "moot_confirm_memory", "moot_move_memory", "moot_retire_fact",
            "moot_update_memory", "moot_withdraw_memory",
        ] {
            #expect(PermissionsWriter.classify(tool) == .allow)
        }

        // Other mutations ask.
        #expect(PermissionsWriter.classify("moot_review_fact") == .ask)
        #expect(PermissionsWriter.classify("moot_migration_confirm") == .ask)
        #expect(PermissionsWriter.classify("moot_reindex") == .ask)
        #expect(PermissionsWriter.classify("moot_reclassify_fdc") == .ask)
        #expect(PermissionsWriter.classify("moot_dream") == .ask)
        // Proposal can settle an existing PROPOSED tunnel; the same tier as
        // review, and the same tier in both ports.
        #expect(PermissionsWriter.classify("moot_propose_contradictions") == .ask)
        #expect(PermissionsWriter.classify("moot_review_tunnel") == .ask)
        // moot_synthesize reads candidates and generates text; no write.
        #expect(PermissionsWriter.classify("moot_synthesize") == .allow)
        #expect(PermissionsWriter.classify("moot_palace_import") == .ask)
        #expect(PermissionsWriter.classify("moot_json_import") == .ask)
        #expect(PermissionsWriter.classify("moot_vault_import") == .ask)
        #expect(PermissionsWriter.classify("moot_vault_export") == .ask)
        #expect(PermissionsWriter.classify("moot_vault_reconcile") == .ask)
        // monitoring_status inspects daemon behaviour without changing it.
        #expect(PermissionsWriter.classify("moot_monitoring_status") == .allow, "inspection only — pure read, no estate writes")

        // Destructive.
        #expect(PermissionsWriter.classify("moot_erase_memory") == .deny)

        // A brand-new, not-yet-triaged tool must land in the safe middle.
        #expect(PermissionsWriter.classify("moot_future_tool") == .ask)
    }
}
