// Integration group: each test opens a real estate, to check that grant and sensitivity audit
// entries take their stamps from the estate's DrawerStore generator (SUBSTRATETYPES_SPEC I-28).
// The file runs a little over 150 lines because the cases share one estate fixture.
use std::sync::Arc;

use genius_locus_kit::audit::{UnifiedAuditEntry, UnifiedAuditVerb};
use genius_locus_kit::{
    glk_flush, CustodyMode, EstateCoordinator, EstateHandle, GrantLifetime, GrantOptions,
    GrantScope, ReSharePermission,
};
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;

const NOW_MS: i64 = 1_750_000_000_000;
const NOW_SECONDS: f64 = 1_750_000_000.0;
const NODE_ID: i32 = 73;

struct EstateFixture {
    coordinator: EstateCoordinator,
    handle: EstateHandle,
    storage: Arc<InMemoryStorage>,
    store: Arc<dyn DrawerStore>,
}

fn open_estate() -> EstateFixture {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(storage.clone(), NOW_MS, Some(HLCGenerator::new(NODE_ID)))
            .expect("drawer store"),
    );
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator
        .open_with_federation(store.clone(), OwnerCredentials::new("audit-stamp-owner"), 0, 100, true)
        .expect("open estate");
    EstateFixture { coordinator, handle, storage, store }
}

fn entries(coordinator: &EstateCoordinator, handle: &EstateHandle, verb: UnifiedAuditVerb) -> Vec<UnifiedAuditEntry> {
    coordinator.audit_log(handle).expect("audit log").ordered_entries()
        .into_iter().filter(|entry| entry.verb == verb).collect()
}

fn hydrate(fixture: &EstateFixture) -> (EstateCoordinator, EstateHandle) {
    let durable = InMemoryStorage::with_estate(Uuid::new_v4());
    glk_flush(fixture.storage.as_ref(), &durable).expect("flush");
    let mut coordinator = EstateCoordinator::new();
    let (handle, _, _) = coordinator.open_hydrating(
        Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
        &durable, OwnerCredentials::new("audit-stamp-owner"), 0, 100, NOW_MS,
    ).expect("hydrate");
    (coordinator, handle)
}

fn record_two_reads(fixture: &mut EstateFixture) {
    let drawer_id = Uuid::new_v4().to_string();
    for _ in 0..2 {
        fixture.coordinator.record_sensitivity_read_under_grant(
            &fixture.handle, AdjectiveSensitivity::Secret, &drawer_id, NOW_MS,
        ).expect("record read");
    }
}

fn issue_and_revoke(fixture: &mut EstateFixture) -> HLC {
    let drawn = fixture.store.draw_audit_stamp(NOW_MS + 5).expect("draw stamp");
    let options = GrantOptions {
        grantee_estate_id: Uuid::new_v4(),
        scope: GrantScope::WholeEstate,
        custody_mode: CustodyMode::HandedOver,
        lifetime: GrantLifetime::Permanent,
        content_level: 0,
        re_share_permission: ReSharePermission::None,
    };
    let grant = fixture.coordinator.issue_grant(&fixture.handle, options, NOW_SECONDS)
        .expect("issue grant").grant;
    fixture.coordinator.revoke_grant(&fixture.handle, grant.id, NOW_SECONDS)
        .expect("revoke grant");
    drawn
}

fn assert_grant_stamps(coordinator: &EstateCoordinator, handle: &EstateHandle, drawn: HLC) {
    let issued = entries(coordinator, handle, UnifiedAuditVerb::GrantIssued);
    let revoked = entries(coordinator, handle, UnifiedAuditVerb::GrantRevoked);
    assert_eq!(issued.len(), 1, "one grant issued entry");
    assert_eq!(revoked.len(), 1, "one grant revoked entry");
    assert!(issued[0].hlc > drawn, "grant issue must follow the earlier store draw");
    assert_eq!(issued[0].hlc.node_id, drawn.node_id, "issue carries the store node id");
    assert!(revoked[0].hlc > issued[0].hlc, "grant revoke must follow issue");
    assert_eq!(revoked[0].hlc.node_id, drawn.node_id, "revoke carries the store node id");
}

#[test]
fn sensitivity_audit_stamp_capture_then_read_same_millisecond() {
    let mut fixture = open_estate();
    let drawer = fixture.coordinator.capture(&fixture.handle, CaptureFrame::new(
        "audit stamp capture", CaptureChannel::Typed, "study", LatticeAnchor::udc("0"), "owner", "test-v1",
    ), NOW_MS).expect("capture");
    fixture.coordinator.record_sensitivity_read_under_grant(
        &fixture.handle, AdjectiveSensitivity::Secret, &drawer.id, NOW_MS,
    ).expect("record read");
    let (reopened, handle) = hydrate(&fixture);
    let captures = entries(&reopened, &handle, UnifiedAuditVerb::Capture);
    let reads = entries(&reopened, &handle, UnifiedAuditVerb::SensitivityReadUnderGrant);
    assert!(!captures.is_empty(), "capture must be present in the audit log");
    assert_eq!(reads.len(), 1, "one sensitivity read");
    let capture = &captures[0].hlc;
    let read = &reads[0].hlc;
    assert_eq!(capture.physical_time, NOW_MS);
    assert_eq!(capture.node_id, NODE_ID);
    assert_eq!(read.node_id, NODE_ID);
    assert!(*read > *capture, "sensitivity read must follow the store capture");
    assert_eq!(reads, entries(&fixture.coordinator, &fixture.handle, UnifiedAuditVerb::SensitivityReadUnderGrant));
}

#[test]
fn sensitivity_audit_stamp_read_under_grant_live() {
    let mut fixture = open_estate();
    record_two_reads(&mut fixture);
    let reads = entries(&fixture.coordinator, &fixture.handle, UnifiedAuditVerb::SensitivityReadUnderGrant);
    assert_eq!(reads.len(), 2, "both identical reads must be recorded");
    assert!(reads[0].hlc < reads[1].hlc, "read stamps must increase");
    assert_eq!(reads[0].hlc.node_id, NODE_ID);
    assert_eq!(reads[1].hlc.node_id, NODE_ID);
}

#[test]
fn sensitivity_audit_stamp_read_under_grant_hydrated() {
    let mut fixture = open_estate();
    record_two_reads(&mut fixture);
    let (reopened, handle) = hydrate(&fixture);
    let reads = entries(&reopened, &handle, UnifiedAuditVerb::SensitivityReadUnderGrant);
    assert_eq!(reads.len(), 2, "both identical reads must survive hydration");
    assert!(reads[0].hlc < reads[1].hlc, "hydrated read stamps must increase");
    assert_eq!(reads[0].hlc.node_id, NODE_ID);
    assert_eq!(reads[1].hlc.node_id, NODE_ID);
    assert_eq!(reads, entries(&fixture.coordinator, &fixture.handle, UnifiedAuditVerb::SensitivityReadUnderGrant));
}

#[test]
fn sensitivity_audit_stamp_grant_issue_revoke_live() {
    let mut fixture = open_estate();
    let drawn = issue_and_revoke(&mut fixture);
    assert_grant_stamps(&fixture.coordinator, &fixture.handle, drawn);
}

#[test]
fn sensitivity_audit_stamp_grant_issue_revoke_hydrated() {
    let mut fixture = open_estate();
    let drawn = issue_and_revoke(&mut fixture);
    let (reopened, handle) = hydrate(&fixture);
    assert_grant_stamps(&reopened, &handle, drawn);
    for verb in [UnifiedAuditVerb::GrantIssued, UnifiedAuditVerb::GrantRevoked] {
        assert_eq!(entries(&reopened, &handle, verb), entries(&fixture.coordinator, &fixture.handle, verb));
    }
}
