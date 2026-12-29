// The one support file of the cascade_rollback_tests suites (small-files rule 4): every fixture,
// fake and assertion helper the suites use lives here, so it runs to 350 lines, past the 150 limit.

use super::*;

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const REASON: &str = "injected predecessor supersede audit refusal";
pub(super) fn frame(content: &str, lineage: Option<Uuid>) -> CaptureFrame {
 let mut f = CaptureFrame::new(content, CaptureChannel::Typed, "cascade-room", LatticeAnchor::udc("004"), "cascade-actor", "minilm-v6");
 f.lineage_id = lineage; f
}
pub(super) struct Fixture { pub(super) estate: Estate, pub(super) base: Arc<dyn Storage>, pub(super) path: Option<std::path::PathBuf> }
impl Drop for Fixture { fn drop(&mut self) { let _ = self.base.close(); if let Some(p) = &self.path { let _ = std::fs::remove_file(p); } } }
pub(super) fn fixture(sqlite: bool, refusing: bool) -> Fixture {
 let path = sqlite.then(|| std::env::temp_dir().join(format!("cascade-{}.sqlite", Uuid::new_v4())));
 let base: Arc<dyn Storage> = if let Some(p) = &path {
 Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path: p.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap())
 } else { Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) };
 let storage: Arc<dyn Storage> = if refusing { Arc::new(RefusingStorage { inner: base.clone() }) } else { base.clone() };
 let store = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
 let estate = Estate::create(store, OwnerCredentials::new("cascade-owner"), None).unwrap();
 Fixture { estate, base, path }
}
pub(super) fn set_state(f: &Fixture, d: &Drawer, state: State) {
 f.base.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".into(), TypedValue::Bitmap((d.adjective_bitmap & !63) | state.raw_value()))]),
 &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(d.id.clone()))).unwrap();
}
pub(super) fn snapshot(f: &Fixture) -> (String, String, String) {
 let mut drawers = f.estate.all_drawers().unwrap(); drawers.sort_by(|a,b| a.id.cmp(&b.id));
 let mut tunnels = f.estate.all_tunnels().unwrap(); tunnels.sort_by(|a,b| a.id.cmp(&b.id));
 let events = f.base.audit_log().iterate(None,None,10000).unwrap();
 (format!("{drawers:?}"), format!("{tunnels:?}"), format!("{events:?}"))
}
pub(super) fn rollback(f: &Fixture, expected: &str, op: impl FnOnce() -> Result<(), LocusKitError>) {
 let before = snapshot(f);
 let error = op().expect_err("capture must refuse");
 match (expected, error) {
 ("audit", LocusKitError::Storage(storage)) => assert_eq!(storage, StorageError::BackendUnavailable { reason: REASON.into() }),
 ("missing", LocusKitError::DrawerNotFound {..}) => (),
 (_, LocusKitError::InvalidContent(reason)) if expected != "audit" => assert!(reason.contains(expected), "original refusal: {reason}"),
 (_, error) => panic!("wrong structured refusal: {error:?}"),
 }
 let after = snapshot(f);
 assert_eq!(after, before, "backend SQLite={}: drawer/tunnel/audit snapshots must remain unchanged", f.path.is_some());
}
/// The gate text a refused supersede of a predecessor in `state` carries. The
/// pending vector names the transition; the other states name only the rule.
pub(super) fn refused_supersede_reason(state: State) -> &'static str {
 if state == State::Pending { "illegal state transition: pending --supersede-->" } else { "illegal state transition:" }
}
/// A refused supersede of a predecessor in `prior`. The state gate refuses the
/// predecessor's flip, so the capture returns `DisciplineViolation` from the
/// predecessor's raw state to superseded (16), carrying the gate's text. Nothing
/// is written: the drawer, tunnel and audit snapshots must remain unchanged.
pub(super) fn rollback_refused_supersede(f: &Fixture, prior: State, reason: &str, op: impl FnOnce() -> Result<(), LocusKitError>) {
 let before = snapshot(f);
 let error = op().expect_err("capture must refuse");
 match &error {
 LocusKitError::DisciplineViolation { from, to, reason: text } => {
 assert_eq!((*from, *to), (prior.raw_value(), State::Superseded.raw_value()), "wrong discipline endpoints: {error:?}");
 assert!(text.contains(reason), "original refusal: {text}");
 }
 _ => panic!("wrong structured refusal: {error:?}"),
 }
 let after = snapshot(f);
 assert_eq!(after, before, "backend SQLite={}: drawer/tunnel/audit snapshots must remain unchanged", f.path.is_some());
}
pub(super) fn run_backends(op: impl Fn(bool) + std::panic::RefUnwindSafe) {
 let mut failures = Vec::new();
 for sqlite in [false,true] { if let Err(e) = std::panic::catch_unwind(|| op(sqlite)) { failures.push((sqlite,e)); } }
 assert!(failures.is_empty(), "backend failures: {:?}", failures.iter().map(|(s,_)| if *s { "SQLite" } else { "InMemory" }).collect::<Vec<_>>());
}
    struct RefusingAuditLog {
        inner: Arc<dyn persistence_kit::audit_log::AuditLog>,
    }

    impl persistence_kit::audit_log::AuditLog for RefusingAuditLog {
        fn append(&self, event: PkAuditEvent) -> persistence_kit::error::StorageResult<()> {
            if event.verb == "supersede" {
                return Err(persistence_kit::error::StorageError::BackendUnavailable {
                    reason: "injected predecessor supersede audit refusal".to_string(),
                });
            }
            self.inner.append(event)
        }
        fn append_batch(
            &self,
            events: Vec<PkAuditEvent>,
        ) -> persistence_kit::error::StorageResult<()> {
            self.inner.append_batch(events)
        }
        fn iterate(
            &self,
            after: Option<substrate_types::hlc::HLC>,
            row_id: Option<persistence_kit::types::RowKey>,
            limit: usize,
        ) -> persistence_kit::error::StorageResult<Vec<PkAuditEvent>> {
            self.inner.iterate(after, row_id, limit)
        }
        fn events_for_row(
            &self,
            row_id: persistence_kit::types::RowKey,
        ) -> persistence_kit::error::StorageResult<Vec<PkAuditEvent>> {
            self.inner.events_for_row(row_id)
        }
        fn row_ids_with_audit_verbs(
            &self,
            row_ids: &[persistence_kit::types::RowKey],
            verbs: &[&str],
        ) -> persistence_kit::error::StorageResult<
            std::collections::HashSet<persistence_kit::types::RowKey>,
        > {
            self.inner.row_ids_with_audit_verbs(row_ids, verbs)
        }
        fn count(&self) -> persistence_kit::error::StorageResult<usize> {
            self.inner.count()
        }
    }

    /// Storage wrapper over real InMemory or SQLite storage whose `audit_log()`
    /// (both direct and transactional) refuses `"supersede"` appends.
    struct RefusingStorage {
        inner: Arc<dyn Storage>,
    }

    impl RefusingStorage {
        fn failing_log(
            log: Arc<dyn persistence_kit::audit_log::AuditLog>,
        ) -> Arc<dyn persistence_kit::audit_log::AuditLog> {
            Arc::new(RefusingAuditLog { inner: log })
        }
    }

    /// Transaction view handed to the block: same row/blob stores as the
    /// real transaction, failing audit log.
    struct FailingTxnView<'a> {
        inner: &'a dyn persistence_kit::storage::StorageTransaction,
    }

    impl persistence_kit::storage::StorageTransaction for FailingTxnView<'_> {
        fn row_store(&self) -> Arc<dyn persistence_kit::row_store::RowStore> {
            self.inner.row_store()
        }
        fn blob_store(&self) -> Arc<dyn persistence_kit::blob_store::BlobStore> {
            self.inner.blob_store()
        }
        fn audit_log(&self) -> Arc<dyn persistence_kit::audit_log::AuditLog> {
            RefusingStorage::failing_log(self.inner.audit_log())
        }
    }

    impl Storage for RefusingStorage {
        fn configuration(&self) -> &persistence_kit::storage::EstateConfiguration {
            self.inner.configuration()
        }
        fn has_no_tables(&self) -> persistence_kit::error::StorageResult<bool> {
            self.inner.has_no_tables()
        }
        fn row_store(&self) -> Arc<dyn persistence_kit::row_store::RowStore> {
            Storage::row_store(&*self.inner)
        }
        fn blob_store(&self) -> Arc<dyn persistence_kit::blob_store::BlobStore> {
            Storage::blob_store(&*self.inner)
        }
        fn audit_log(&self) -> Arc<dyn persistence_kit::audit_log::AuditLog> {
            Self::failing_log(Storage::audit_log(&*self.inner))
        }
        fn observer(&self) -> Arc<dyn persistence_kit::observer::StorageObserver> {
            self.inner.observer()
        }
        fn open(
            &self,
            schema: &persistence_kit::schema::SchemaDeclaration,
        ) -> persistence_kit::error::StorageResult<()> {
            self.inner.open(schema)
        }
        fn close(&self) -> persistence_kit::error::StorageResult<()> {
            self.inner.close()
        }
        fn current_schema_version(&self) -> persistence_kit::error::StorageResult<i32> {
            self.inner.current_schema_version()
        }
        fn current_schema_version_for(&self, kit_id: &str) -> persistence_kit::error::StorageResult<i32> {
            self.inner.current_schema_version_for(kit_id)
        }
        fn open_existing(
            &self,
            schema: &persistence_kit::schema::SchemaDeclaration,
        ) -> persistence_kit::error::StorageResult<()> {
            self.inner.open_existing(schema)
        }
        fn rename_schema_kit(
            &self,
            old_kit_id: &str,
            new_kit_id: &str,
        ) -> persistence_kit::error::StorageResult<persistence_kit::storage::SchemaKitRenameOutcome>
        {
            self.inner.rename_schema_kit(old_kit_id, new_kit_id)
        }
        fn migrate(
            &self,
            schema: &persistence_kit::schema::SchemaDeclaration,
        ) -> persistence_kit::error::StorageResult<()> {
            self.inner.migrate(schema)
        }
        fn transaction(
            &self,
            isolation: IsolationLevel,
            block: &mut dyn FnMut(
                &dyn persistence_kit::storage::StorageTransaction,
            ) -> persistence_kit::error::StorageResult<()>,
        ) -> persistence_kit::error::StorageResult<()> {
            self.inner
                .transaction(isolation, &mut |txn| block(&FailingTxnView { inner: txn }))
        }
        fn open_existing_for_upgrade(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
        fn database_has_user_tables(&self) -> persistence_kit::error::StorageResult<bool> { self.inner.database_has_user_tables() }
    }


pub(super) fn named(prior: &str, lineage: Option<Uuid>) -> CaptureFrame {
 let mut f=frame("named successor metadata",lineage);
 f.prior_id=Some(prior.to_owned());
 f.subject=Some("Named successor subject.".into());
 f.event_time=Some(NOW-1000); f.capture_date=Some(NOW+100);
 f.feature_flags=crate::drawer_operational::DrawerFeatureFlags::HAS_LINKS;
 f.exportability=crate::adjectives::AdjectiveExportability::Public;
 f
}

/// Two historically live rows, made without allowing setup's implicit cascade
/// to consume either. Fixed ids make the tie vector deterministic on both stores.
pub(super) fn ordered_heads(f: &Fixture, same_time: bool) -> (Drawer, Drawer) {
    let lineage = Uuid::new_v4();
    let mut older = Drawer::new("00000000-0000-4000-8000-000000000010",
        "older head", "00000000-0000-4000-8000-000000000001",
        "head-actor", NOW, "minilm-v6");
    older.udc_code = "004".into();
    older.lineage_id = lineage;
    f.estate.store.add_drawer(&older, NOW).unwrap();
    set_state(f, &older, State::Accepted);
    let mut newer = older.clone();
    newer.id = "00000000-0000-4000-8000-000000000020".into();
    newer.content = "newer head".into();
    newer.filed_at = if same_time { NOW } else { NOW + 1_000 };
    f.estate.store.add_drawer(&newer, newer.filed_at).unwrap();
    set_state(f, &older, State::Active);
    (older, newer)
}

pub(super) fn lineage_pair(f: &Fixture, prior_state: State, sibling_state: State) -> (Drawer, Drawer) {
    let lineage = Uuid::parse_str("0A1B2C3D-4E5F-4A6B-8C7D-9E0F1A2B3C4D").unwrap();
    let prior = f.estate.capture(frame("named lineage prior", Some(lineage)), NOW).unwrap();
    set_state(f, &prior, State::Accepted);
    let sibling = f.estate.capture(frame("lineage sibling", Some(prior.lineage_id)), NOW + 1_000).unwrap();
    set_state(f, &prior, prior_state);
    set_state(f, &sibling, sibling_state);
    (prior, sibling)
}

/// One indexed outgoing read is the complete supersede record, including batch
/// captures which flip nothing. An optional source disambiguates batch targets.
pub(super) fn assert_supersedes(f: &Fixture, sources: &[String], targets: &[(&str, Option<&str>)]) {
    use crate::{tunnel::TunnelReadDirection, tunnel_operational::TunnelKind};
    let tunnels = f.estate.active_tunnels_touching(&[TunnelKind::Supersedes], sources,
        TunnelReadDirection::Outgoing).unwrap();
    assert_eq!(tunnels.len(), targets.len(), "exactly one supersedes tunnel per flip: {tunnels:?}");
    for &(target, source) in targets {
        let source = source.unwrap_or(&sources[0]);
        let expected = format!("supersedes:{source}:{target}");
        let matches: Vec<_> = tunnels.iter().filter(|t| t.id == expected).collect();
        assert_eq!(matches.len(), 1, "missing or duplicated {expected}");
        assert_eq!(matches[0].source_drawer_id.as_deref(), Some(source));
        assert_eq!(matches[0].target_drawer_id.as_deref(), Some(target));
    }
}

/// The metadata defaults must refuse, rather than forwarding to these recording
/// ordinary entry points. This fake intentionally implements neither metadata method.
#[derive(Default)]
pub(super) struct DefaultMetadataStore {
    pub(super) writes: std::sync::atomic::AtomicUsize,
}
impl crate::drawer_store::DrawerStore for DefaultMetadataStore {
    fn read_manifest(&self) -> Result<crate::manifest::ManifestValues, LocusKitError> {
        Err(LocusKitError::DatabaseUnavailable("fake has no manifest".into()))
    }
    fn set_meta(&self, _: &str, _: &str) -> Result<(), LocusKitError> {
        self.writes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
    fn all_drawers(&self) -> Result<Vec<Drawer>, LocusKitError> { Ok(vec![]) }
    fn room_level_fingerprints(&self) -> Result<Vec<crate::container_fingerprint_store::RoomLevelEntry>, LocusKitError> { Ok(vec![]) }
    fn add_drawer(&self, _: &Drawer, _: i64) -> Result<(), LocusKitError> {
        self.writes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
    fn insert_capture_batch(&self, _: &[Drawer], _: i64) -> Result<(), LocusKitError> {
        self.writes.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }
}

pub(super) fn assert_implicit_order(sqlite: bool, same_time: bool) {
    let f = fixture(sqlite, false);
    let (older, newer) = ordered_heads(&f, same_time);
    let older_before = f.estate.get_drawer(&older.id).unwrap().unwrap();
    let successor = f.estate.capture(frame("ordered successor", Some(older.lineage_id)), NOW + 2_000).unwrap();
    assert_eq!(f.estate.get_drawer(&newer.id).unwrap().unwrap().state(), State::Superseded,
        "SQLite={sqlite}: implicit selection must choose filed_at DESC, id DESC");
    assert_eq!(f.estate.get_drawer(&older.id).unwrap().unwrap(), older_before);
    assert_supersedes(&f, &[successor.id], &[(&newer.id, None)]);
    // The revive guard must choose the same total order over its wider state set.
    let f = fixture(sqlite, false);
    let (older, newer) = ordered_heads(&f, same_time);
    assert_eq!(f.estate.store.living_successor_in_lineage(&older.lineage_id.to_string(),
        "00000000-0000-4000-8000-000000000099").unwrap(), Some(newer.id));
}

pub(super) fn named_success(sqlite: bool,state: State,matching: bool,batch: bool) {
 let f=fixture(sqlite,false);
 let old=f.estate.capture(frame("named predecessor",Some(Uuid::new_v4())),NOW).unwrap();
 set_state(&f,&old,state);
 let input=named(&old.id,matching.then_some(old.lineage_id));
 let count=f.base.audit_log().count().unwrap();
 let successor=if batch { f.estate.capture_batch(vec![input.clone()],NOW+1000).unwrap().remove(0) }
 else { f.estate.capture(input.clone(),NOW+1000).unwrap() };
 assert_eq!(successor,f.estate.get_drawer(&successor.id).unwrap().unwrap());
 assert_eq!(successor.lineage_id,old.lineage_id);
 assert_eq!(successor.content,input.content); assert_eq!(successor.subject,input.subject);
 assert_eq!(successor.event_time,input.event_time.unwrap());
 assert_eq!(successor.added_by,input.added_by); assert_eq!(successor.embedding_model_id,input.embedding_model_id);
 assert_ne!(successor.operational_bitmap & input.feature_flags,0);
 assert_eq!(successor.exportability(),input.exportability);
 if batch { assert_eq!(successor.filed_at,input.capture_date.unwrap()); }
 assert_eq!(f.estate.get_drawer(&old.id).unwrap().unwrap().state(),State::Superseded);
 let tunnels=f.estate.all_tunnels().unwrap().into_iter().filter(|t|t.kind==crate::tunnel_operational::TunnelKind::Supersedes).collect::<Vec<_>>();
 assert_eq!(tunnels.len(),1); assert_eq!(tunnels[0].source_drawer_id.as_deref(),Some(successor.id.as_str()));
 assert_eq!(tunnels[0].target_drawer_id.as_deref(),Some(old.id.as_str()));
 let events=f.estate.store.audit_events_for_row(&old.id).unwrap();
 assert_eq!(events.iter().filter(|e|e.verb=="supersede").count(),1);
 assert!(events.iter().all(|e|e.verb!="withdraw"));
 let genesis=f.estate.store.audit_events_for_row(&successor.id).unwrap(); assert_eq!(genesis.len(),1); assert_eq!(genesis[0].verb,"capture");
 assert_eq!(f.base.audit_log().count().unwrap(),count+2);
}
pub(super) fn named_refusal(sqlite: bool,state: State,absent: bool,mismatch: bool,batch: bool) {
 let f=fixture(sqlite,false);
 let old=f.estate.capture(frame("refusal predecessor",Some(Uuid::new_v4())),NOW).unwrap(); set_state(&f,&old,state);
 let target=if absent { Uuid::new_v4().to_string() } else { old.id.clone() };
 let input=named(&target,mismatch.then(Uuid::new_v4));
 let earlier=if batch { Some(f.estate.capture(frame("earlier active head",Some(Uuid::new_v4())),NOW).unwrap()) } else { None };
 let refuse=|| {
 let result=if let Some(head)=earlier { f.estate.capture_batch(vec![named(&head.id,None),input],NOW+1000).map(|_|()) }
 else { f.estate.capture(input,NOW+1000).map(|_|()) };
 if absent { assert_eq!(result.as_ref().unwrap_err(), &LocusKitError::DrawerNotFound {id:target}); }
 result
 };
 if absent { rollback(&f,"missing",refuse) }
 else if mismatch { rollback(&f,"lineage",refuse) }
 else { rollback_refused_supersede(&f,state,refused_supersede_reason(state),refuse) }
}
