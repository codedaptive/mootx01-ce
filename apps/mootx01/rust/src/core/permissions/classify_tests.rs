// codechi:test zit
use super::*;

// MARK/NOTE: mirrors Swift PermissionsWriterTests.classifyTiers.
#[test]
fn classify_reads_writes_and_memory_edits_allow_other_mutations_ask_destructive_deny() {
    assert_eq!(classify("moot_estate_ping"), Tier::Allow);
    assert_eq!(classify("moot_memory_search"), Tier::Allow, "a search is a read — must not ask");
    assert_eq!(classify("moot_memory_get"), Tier::Allow, "fetch-by-id is a read — must not ask");
    assert_eq!(classify("moot_connection_proposals"), Tier::Allow, "proposals listing is a read");
    assert_eq!(classify("moot_lens_keystones"), Tier::Allow, "every lens is a read");
    assert_eq!(classify("moot_file_memory"), Tier::Allow);
    assert_eq!(classify("moot_file_fact"), Tier::Allow);
    assert_eq!(classify("moot_write_journal"), Tier::Allow);
    assert_eq!(classify("moot_link_memories"), Tier::Allow);

    for tool in [
        "moot_confirm_memory", "moot_move_memory", "moot_retire_fact",
        "moot_update_memory", "moot_withdraw_memory",
    ] {
        assert_eq!(classify(tool), Tier::Allow, "{tool}");
    }
    assert_eq!(classify("moot_dream"), Tier::Ask);
    assert_eq!(classify("moot_reindex"), Tier::Ask);
    assert_eq!(classify("moot_palace_import"), Tier::Ask);
    assert_eq!(classify("moot_json_import"), Tier::Ask);
    assert_eq!(classify("moot_vault_import"), Tier::Ask);
    // Proposal can settle an existing PROPOSED tunnel; the same tier as
    // review, and the same tier in both ports.
    assert_eq!(classify("moot_propose_contradictions"), Tier::Ask);
    assert_eq!(classify("moot_review_tunnel"), Tier::Ask);
    // moot_monitoring_status is inspection-only in v2 — pure read, no estate writes.
    assert_eq!(classify("moot_monitoring_status"), Tier::Allow, "inspection-only in v2 — pure read, no estate writes");

    assert_eq!(classify("moot_erase_memory"), Tier::Deny);

    // Untriaged tool — safe middle.
    assert_eq!(classify("moot_future_tool"), Tier::Ask);
}
