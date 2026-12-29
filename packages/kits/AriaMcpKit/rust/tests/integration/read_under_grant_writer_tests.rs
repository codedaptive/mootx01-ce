// codechi:test rit
//! The read-under-grant writer against a real in-memory estate.
use aria_mcp::estate_registry::EstateRegistry;
use aria_mcp::v2::read_under_grant_audit::ReadUnderGrantCandidate;
use aria_mcp::v2::write_read_under_grant::write_read_under_grant;
use genius_locus_kit::audit::UnifiedAuditVerb;
use locus_kit::adjectives::AdjectiveSensitivity::{self, Restricted};

const FIRST: &str = "CCCCCCCC-CCCC-4CCC-8CCC-CCCCCCCCCCCC";

fn candidate(id: &str, sensitivity: AdjectiveSensitivity) -> ReadUnderGrantCandidate {
    ReadUnderGrantCandidate { id: id.to_owned(), sensitivity }
}

#[test]
fn write_read_under_grant_refuses_a_non_uuid_drawer_id() {
    // (drawer id, result, read-under-grant rows written)
    for (id, expected, rows) in [("not-a-uuid", Err(()), 0), (FIRST, Ok(()), 1)] {
        let registry = EstateRegistry::new_inmemory_bare();
        let mut coordinator = registry.default.coord.lock().unwrap();
        let result = write_read_under_grant(&mut coordinator, &registry.default.handle, &candidate(id, Restricted), 1_700_000_000_000);
        assert_eq!(result, expected, "{id}");
        let written = coordinator.audit_log(&registry.default.handle).unwrap().ordered_entries().into_iter()
            .filter(|entry| entry.verb == UnifiedAuditVerb::SensitivityReadUnderGrant).count();
        assert_eq!(written, rows, "{id}");
    }
}
