// sensitivity_audit_verbs.rs — out-of-band sensitivity grants (Audit) parity coverage.
//
// Mirrors Swift `SensitivityAuditVerbsTests.swift`. Same harness shape as
// grants_parity/coordinator_grant_surface.rs's GRT-03 coordinator integration tests.

use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use std::sync::Arc;
use uuid::Uuid;

const NOW_MS: i64 = 1_700_000_000_000;
const WINDOW_ENDS_AT_MS: i64 = 1_700_000_300_000;

// Deliberately exposes no Storage while retaining a valid estate manifest.
struct StorageLessDrawerStore(InMemoryDrawerStore);

impl DrawerStore for StorageLessDrawerStore {
    fn read_manifest(&self) -> Result<locus_kit::manifest::ManifestValues, locus_kit::error::LocusKitError> {
        self.0.read_manifest()
    }

    fn set_meta(&self, key: &str, value: &str) -> Result<(), locus_kit::error::LocusKitError> {
        self.0.set_meta(key, value)
    }

    fn all_drawers(&self) -> Result<Vec<locus_kit::drawer::Drawer>, locus_kit::error::LocusKitError> {
        self.0.all_drawers()
    }

    fn room_level_fingerprints(&self) -> Result<Vec<locus_kit::container_fingerprint_store::RoomLevelEntry>, locus_kit::error::LocusKitError> {
        self.0.room_level_fingerprints()
    }
}

#[test]
fn sensitivity_audit_writer_fails_without_durable_storage() {
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(StorageLessDrawerStore(InMemoryDrawerStore::new(NOW_MS / 1000, None).unwrap()));
    assert!(store.storage().is_none());
    let h = coord.open(store, OwnerCredentials::new("storage-less-sensitivity-owner"), 0, 100).expect("open without storage");
    let grant_id = Uuid::new_v4();
    let drawer_id = Uuid::new_v4().to_string();
    let mut failures = Vec::new();
    for writer in ["issued", "denied", "revoked", "read-under-grant", "denials-suppressed"] {
        let before = coord.audit_log(&h).unwrap().ordered_entries();
        let result = match writer {
            "issued" => coord.record_sensitivity_grant_issued(&h, AdjectiveSensitivity::Secret, grant_id, WINDOW_ENDS_AT_MS, NOW_MS),
            "denied" => coord.record_sensitivity_grant_denied(&h, AdjectiveSensitivity::Restricted, NOW_MS),
            "revoked" => coord.record_sensitivity_grant_revoked(&h, AdjectiveSensitivity::Secret, grant_id, NOW_MS),
            "read-under-grant" => coord.record_sensitivity_read_under_grant(&h, AdjectiveSensitivity::Restricted, &drawer_id, NOW_MS),
            _ => coord.record_sensitivity_grant_denials_suppressed(&h, AdjectiveSensitivity::Secret, WINDOW_ENDS_AT_MS, NOW_MS),
        };
        if !matches!(&result, Err(genius_locus_kit::GeniusLocusKitError::UnderlyingEstateFailure { reason }) if reason == "no durable storage for the sensitivity audit row") {
            failures.push(format!("{writer}: expected UnderlyingEstateFailure with exact missing-storage reason, got {result:?}"));
        }
        let after = coord.audit_log(&h).unwrap().ordered_entries();
        if before != after {
            failures.push(format!("{writer}: RAM audit changed after missing-storage write ({} -> {} entries)", before.len(), after.len()));
        }
    }
    let before = coord.audit_log(&h).unwrap().ordered_entries();
    let malformed = coord.record_sensitivity_read_under_grant(&h, AdjectiveSensitivity::Secret, "not-a-uuid", NOW_MS);
    assert_eq!(malformed.expect_err("expected malformed drawer error before durable append").to_string(), "drawer id 'not-a-uuid' is not a hyphenated UUID");
    assert_eq!(before, coord.audit_log(&h).unwrap().ordered_entries());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn denials_suppressed_row_carries_the_window_end() {
    use genius_locus_kit::audit::{AuditTier, UnifiedAuditValue, UnifiedAuditVerb};
    for (tier, token) in [(AdjectiveSensitivity::Restricted, "restricted"), (AdjectiveSensitivity::Secret, "secret")] {
        let (mut coord, h) = open_coord();
        for _ in 0..2 {
            coord.record_sensitivity_grant_denials_suppressed(&h, tier, WINDOW_ENDS_AT_MS, NOW_MS).expect("record suppression");
        }
        let suppressed = coord.audit_log(&h).unwrap().ordered_entries();
        assert_eq!(suppressed.len(), 2);
        coord.record_sensitivity_grant_denied(&h, tier, NOW_MS).expect("ordinary denial");
        let all = coord.audit_log(&h).unwrap().ordered_entries();
        assert_eq!(all.len(), 3);
        for (index, entry) in all.iter().enumerate() {
            assert!(all[..index].iter().all(|earlier| earlier.row_id != entry.row_id), "every denial needs a fresh row UUID");
            assert_eq!(entry.verb, UnifiedAuditVerb::SensitivityGrantDenied);
            assert_eq!(entry.field_path, token);
            assert_eq!(entry.tier, AuditTier::Locus);
            assert_eq!(entry.before_value, UnifiedAuditValue::Null);
            assert_eq!(entry.origin_row_id, None);
            assert_eq!(entry.hlc.physical_time, NOW_MS);
        }
        for entry in &suppressed {
            assert_eq!(entry.after_value, UnifiedAuditValue::Integer(WINDOW_ENDS_AT_MS), "{token} suppression must carry the window end");
        }
        let ordinary = all.iter().find(|entry| suppressed.iter().all(|s| s.row_id != entry.row_id)).expect("ordinary denial row");
        assert_eq!(ordinary.after_value, UnifiedAuditValue::Null);
    }
}

fn open_coord() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW_MS / 1000, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("sensitivity-audit-owner"), 0, 100).expect("open");
    (coord, handle)
}

#[test]
fn record_sensitivity_grant_issued_emits_expected_entry() {
    let (mut coord, h) = open_coord();
    let grant_id = Uuid::new_v4();
    let expires_at_ms = NOW_MS + 30 * 60 * 1000;
    coord
        .record_sensitivity_grant_issued(&h, AdjectiveSensitivity::Secret, grant_id, expires_at_ms, NOW_MS)
        .expect("record issued");

    let log = coord.audit_log(&h).expect("audit log");
    let entries: Vec<_> = log
        .ordered_entries()
        .into_iter()
        .filter(|e| e.verb == genius_locus_kit::audit::UnifiedAuditVerb::SensitivityGrantIssued)
        .collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].field_path, "secret");
}

#[test]
fn record_sensitivity_grant_denied_emits_expected_entry() {
    let (mut coord, h) = open_coord();
    coord
        .record_sensitivity_grant_denied(&h, AdjectiveSensitivity::Restricted, NOW_MS)
        .expect("record denied");

    let log = coord.audit_log(&h).expect("audit log");
    let entries: Vec<_> = log
        .ordered_entries()
        .into_iter()
        .filter(|e| e.verb == genius_locus_kit::audit::UnifiedAuditVerb::SensitivityGrantDenied)
        .collect();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].field_path, "restricted");
}

#[test]
fn record_sensitivity_grant_revoked_correlates_with_issued_by_row_id() {
    let (mut coord, h) = open_coord();
    let grant_id = Uuid::new_v4();
    coord
        .record_sensitivity_grant_issued(&h, AdjectiveSensitivity::Restricted, grant_id, NOW_MS + 3_600_000, NOW_MS)
        .unwrap();
    coord
        .record_sensitivity_grant_revoked(&h, AdjectiveSensitivity::Restricted, grant_id, NOW_MS + 60_000)
        .unwrap();

    let log = coord.audit_log(&h).expect("audit log");
    let all = log.ordered_entries();
    let issued = all.iter().find(|e| e.verb == genius_locus_kit::audit::UnifiedAuditVerb::SensitivityGrantIssued).unwrap();
    let revoked = all.iter().find(|e| e.verb == genius_locus_kit::audit::UnifiedAuditVerb::SensitivityGrantRevoked).unwrap();
    assert_eq!(issued.row_id, revoked.row_id, "revoked entry must correlate with issued entry by row_id");
}

#[test]
fn record_sensitivity_read_under_grant_refuses_a_malformed_drawer_id() {
    let cases = [
        ("not-a-uuid", Some("drawer id 'not-a-uuid' is not a hyphenated UUID")),
        ("{E621E1F8-C36C-495A-93FC-0C247A3E6E5F}", Some("drawer id '{E621E1F8-C36C-495A-93FC-0C247A3E6E5F}' is not a hyphenated UUID")),
        ("urn:uuid:E621E1F8-C36C-495A-93FC-0C247A3E6E5F", Some("drawer id 'urn:uuid:E621E1F8-C36C-495A-93FC-0C247A3E6E5F' is not a hyphenated UUID")),
        ("E621E1F8C36C495A93FC0C247A3E6E5F", Some("drawer id 'E621E1F8C36C495A93FC0C247A3E6E5F' is not a hyphenated UUID")),
        ("E621E1F8-C36C-495A-93FC-0C247A3E6E5F", None),
        ("e621e1f8-c36c-495a-93fc-0c247a3e6e5f", None),
    ];
    let mut failures = Vec::new();
    for (drawer_id, expected_error) in cases {
        let (mut coord, h) = open_coord();
        let result = coord.record_sensitivity_read_under_grant(&h, AdjectiveSensitivity::Secret, drawer_id, NOW_MS);
        let error = result.err().map(|e| e.to_string());
        if error.as_deref() != expected_error {
            failures.push(format!("{drawer_id}: expected {expected_error:?}, got {error:?}"));
        }
        let entries: Vec<_> = coord.audit_log(&h).expect("audit log").ordered_entries().into_iter()
            .filter(|e| e.verb == genius_locus_kit::audit::UnifiedAuditVerb::SensitivityReadUnderGrant).collect();
        if expected_error.is_some() {
            if !entries.is_empty() {
                failures.push(format!("{drawer_id}: expected no rows, got {}", entries.len()));
            }
        } else if entries.len() != 1 || entries[0].row_id != genius_locus_kit::audit::EntryUUID(0xe621e1f8c36c495a93fc0c247a3e6e5fu128.to_be_bytes()) || entries[0].field_path != "secret" {
            failures.push(format!("{drawer_id}: expected one row with the drawer UUID and secret field path, got {entries:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// Rust's `UnifiedAuditVerb` carries `GrantIssued`/`GrantRevoked` (the FUP-C /
// audit-log grant-lifecycle seam durably appends them —
// `EstateCoordinator::issue_grant`/`revoke_grant`), so there is something to
// accidentally reuse. The Rust equivalent of Swift's
// `sensitivityGrantVerbsNeverReuseFederationReservedVerbs` is
// `grant_verbs_never_collide_with_sensitivity_verbs` in
// `audit_durability_grant_sensitivity/verb_round_trip.rs`.
