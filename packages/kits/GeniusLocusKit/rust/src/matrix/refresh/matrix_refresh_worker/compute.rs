// matrix/refresh/matrix_refresh_worker/compute.rs — one refresh pass: audit
// replay, event times, fold, decay, stage and publish. Over 150 lines: the pass
// is one method that cannot be cut without a logic edit.
use persistence_kit::*;
use std::collections::{HashMap, HashSet};
use std::sync::{atomic::Ordering, Arc};
use substrate_types::hlc::HLC;

use super::super::{MatrixRefreshLimits, RefreshResult};
use super::MatrixRefreshWorker;
use crate::audit::{EntryUUID, UnifiedAuditLog};
use crate::matrix::record_store::{check_cancel, corrupt};
use crate::matrix::{MatrixRecordError, MatrixRecordStore, MatrixTier};

impl MatrixRefreshWorker {
    pub(super) fn compute(
        &self,
        now_millis: i64,
        limits: MatrixRefreshLimits,
        training: bool,
    ) -> RefreshResult {
        let store = MatrixRecordStore::new(self.storage.clone());
        if !self.frozen {
            store.attach()?;
        }
        let expected = store.active_generation(&self.id)?;
        let mut tier = match store.load(&self.id, limits.cells) {
            Ok(tier) => tier,
            Err(MatrixRecordError::Corrupt(_)) => None,
            Err(error) => return Err(error),
        };
        if let Some(tier) = &tier {
            *self.serving.write().unwrap() = Some(Arc::new(tier.clone()));
        }
        let source_count = self.storage.audit_log().count()?;
        let mut log = UnifiedAuditLog::new();
        let mut after = None;
        let mut count = 0;
        loop {
            check_cancel(&self.cancel)?;
            let page = self.storage.audit_log().iterate(after, None, 1024)?;
            if page.is_empty() {
                break;
            }
            count += page.len();
            if count > limits.audit_events {
                return Err(MatrixRecordError::WorkingSetLimit(
                    "audit replay exceeds configured event limit; refresh deferred".into(),
                ));
            }
            for event in &page {
                for entry in crate::hydration::bridge_storage_audit_event(event) {
                    log.add(entry);
                }
            }
            after = page.last().map(|e| e.hlc);
            if page.len() < 1024 {
                break;
            }
            std::thread::yield_now();
        }
        if training
            && !crate::training::TrainingThresholdGate::default()
                .decide(crate::training::TrainingThresholdGate::transition_count(
                    &log,
                ))
                .is_active()
        {
            return Ok(None);
        }
        let mut times = HashMap::new();
        let mut last_id: Option<String> = None;
        loop {
            check_cancel(&self.cancel)?;
            let predicate = last_id.as_ref().map(|id| {
                StoragePredicate::Gt(Column::new("drawers", "id"), TypedValue::Text(id.clone()))
            });
            let page = self.storage.row_store().query_projected(
                "drawers",
                &["id", "eventTime", "filedAt"],
                predicate.as_ref(),
                &[OrderClause::ascending(Column::new("drawers", "id"))],
                Some(1024),
                None,
            )?;
            if page.is_empty() {
                break;
            }
            for row in &page {
                if let Some(TypedValue::Text(id)) = row.get("id") {
                    if let Ok(id) = uuid::Uuid::parse_str(id) {
                        let time = match row.get("eventTime") {
                            Some(TypedValue::Timestamp(t)) => Some(*t),
                            _ => match row.get("filedAt") {
                                Some(TypedValue::Timestamp(t)) => Some(*t),
                                _ => None,
                            },
                        };
                        if let Some(time) = time {
                            times.insert(EntryUUID(id.as_u128().to_be_bytes()), time);
                        }
                    }
                }
            }
            if times.len() > limits.source_rows {
                return Err(MatrixRecordError::WorkingSetLimit(
                    "matrix event-time budget exceeded".into(),
                ));
            }
            last_id = page.last().and_then(|r| match r.get("id") {
                Some(TypedValue::Text(id)) => Some(id.clone()),
                _ => None,
            });
            if last_id.is_none() {
                return Err(corrupt("drawer metadata has no cursor"));
            }
            if page.len() < 1024 {
                break;
            }
        }
        if count != source_count || self.storage.audit_log().count()? != source_count {
            return Err(MatrixRecordError::SourceChanged);
        }
        check_cancel(&self.cancel)?;
        // Test seam: a pass armed by a test parks here, after the audit replay and
        // before decay and publication. No lock is held at this point.
        #[cfg(feature = "test-seams")]
        self.test_seams.park_if_armed();
        if let Some(tier) = &mut tier {
            tier.incremental_update(&log, &times);
        } else {
            tier = Some(MatrixTier::full_rebuild(&log, &times));
        }
        let mut tier = tier.unwrap();
        tier.co_occurrence_decayed = MatrixTier::decayed_co_occurrence(&log, now_millis);
        check_cancel(&self.cancel)?;
        tier.temporal_causality_decayed =
            MatrixTier::rebuild_temporal_from_with_decay(&log, HLC::ZERO, &times, Some(now_millis))
                .temporal_causality_decayed;
        tier.decayed_as_of_ms = now_millis;
        check_cancel(&self.cancel)?;
        if self.frozen {
            return Ok(Some(Arc::new(tier)));
        }
        // Bound abandoned staging across repeated publication failures.
        store.prune(&self.id, &expected.iter().cloned().collect(), &self.cancel)?;
        let gen = uuid::Uuid::new_v4().to_string();
        store.stage(
            &self.id,
            &tier,
            &gen,
            now_millis,
            limits.cells,
            &self.cancel,
        )?;
        store.publish(
            &self.id,
            &gen,
            expected.as_deref(),
            Some(source_count),
            &self.cancel,
        )?;
        // Publication is committed even if the separately retryable prune fails.
        let tier = Arc::new(tier);
        if !self.cancel.load(Ordering::Acquire) {
            *self.serving.write().unwrap() = Some(tier.clone());
        }
        store.prune(
            &self.id,
            &std::iter::once(gen.clone())
                .chain(expected)
                .collect::<HashSet<_>>(),
            &self.cancel,
        )?;
        let record = store.state(&self.id)?;
        let mut state = self.state.lock().unwrap();
        state.status.generation = Some(gen);
        if let Some(record) = record {
            if let Some(TypedValue::Text(p)) = record.get("migration_phase") {
                state.status.migration_phase = p.clone();
            }
            if let Some(TypedValue::Int(n)) = record.get("reclaimed_bytes") {
                state.status.reclaimed_bytes = *n;
            }
        }
        Ok(Some(tier))
    }
}
