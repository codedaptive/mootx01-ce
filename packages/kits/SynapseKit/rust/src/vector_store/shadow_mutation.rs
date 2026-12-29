//! The shadow mutation boundary of `VectorStore`: the serializable
//! transaction that hands a body its session rows, and the participants
//! that allocate, publish, clear and abandon building generations inside it.
//!
//! The boundary and the session helpers it shares with the participants are
//! here; the participants are in `shadow_mutation/participants.rs`.

use super::shadow_mutation_rows::ShadowMutationRows;
use super::shadow_session::{session_for_rows, ShadowEffect, ShadowOperation, ShadowSessionState};
use super::shadow_sessions::shadow_sessions;
use super::{ShadowSession, VectorStore, SHADOW_BUSY};
use crate::error::SynapseKitError;
use persistence_kit::{with_transaction, Column, IsolationLevel, RowStore, StoragePredicate, TypedValue};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

mod participants;
mod shadow_context_drop;

thread_local! {
    static SHADOW_CONTEXT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

struct ShadowContext;

enum ShadowBoundaryError<E> {
    Body(E),
    Owner(SynapseKitError),
}

impl VectorStore {
    /// Run row mutations and shadow participants in one serializable storage transaction.
    /// Body errors are returned unchanged; only boundary failures use `owner_error`.
    /// After success, publish the resident index and rebuild each published model's HNSW
    /// graph outside any transaction. Until a rebuild applies, exact float search answers.
    pub fn with_shadow_mutation_transaction<T, E>(
        &self,
        body: impl FnOnce(&Arc<dyn RowStore>) -> Result<T, E>,
        owner_error: impl FnOnce(SynapseKitError) -> E,
    ) -> Result<T, E> {
        let outcome = (|| {
            if SHADOW_CONTEXT.get() {
                return Err(ShadowBoundaryError::Owner(SynapseKitError::StoreUnavailable(SHADOW_BUSY.into())));
            }
            self.admission.check_idle().map_err(ShadowBoundaryError::Owner)?;
            self.ensure_commit_observer().map_err(ShadowBoundaryError::Owner)?;
            SHADOW_CONTEXT.set(true);
            let _context = ShadowContext;
            // These guards outlive PK's closure, including commit delivery and effects.
            // Release admission before the mutation guard's final revision movement.
            let mut mutation = None;
            let mut exclusive = None;
            let mut session = None;
            let mut body = Some(body);
            let mut value = None;
            with_transaction(
                self.storage.as_ref(), IsolationLevel::Serializable,
                |txn| {
                    let active = Arc::new(ShadowSession {
                        admission: Arc::clone(&self.admission), owner: Arc::downgrade(&self.state),
                        rows: txn.row_store(), wrapper: OnceLock::new(),
                        thread: std::thread::current().id(),
                        state: Mutex::new(ShadowSessionState::default()), finished: Condvar::new(),
                    });
                    exclusive = Some(self.admission.exclusive(&active).map_err(ShadowBoundaryError::Owner)?);
                    mutation = Some(self.begin_durable_mutation().map_err(ShadowBoundaryError::Owner)?);
                    let rows: Arc<dyn RowStore> = Arc::new(ShadowMutationRows { session: Arc::clone(&active) });
                    let _ = active.wrapper.set(Arc::downgrade(&rows));
                    shadow_sessions().lock().unwrap_or_else(|p| p.into_inner()).push(Arc::downgrade(&active));
                    session = Some(Arc::clone(&active));
                    let result = match body.take() {
                        Some(body) => body(&rows).map_err(ShadowBoundaryError::Body),
                        None => return Err(ShadowBoundaryError::Owner(SynapseKitError::StoreUnavailable(
                            "storage invoked the shadow transaction body more than once".into()))),
                    };
                    let closed = active.close();
                    value = Some(result?);
                    closed.map_err(ShadowBoundaryError::Owner)
                },
                |error| ShadowBoundaryError::Owner(SynapseKitError::StoreUnavailable(error.to_string())),
            )?;
            if let Some(session) = session {
                self.apply_shadow_effects(&session);
            }
            drop(exclusive);
            drop(mutation);
            value.ok_or_else(|| ShadowBoundaryError::Owner(SynapseKitError::StoreUnavailable(
                "storage did not invoke the shadow transaction body".into())))
        })();
        match outcome {
            Ok(value) => Ok(value),
            Err(ShadowBoundaryError::Body(error)) => Err(error),
            Err(ShadowBoundaryError::Owner(error)) => Err(owner_error(error)),
        }
    }

    pub(super) fn shadow_participant(
        &self, rows: &Arc<dyn RowStore>,
    ) -> Result<(Arc<ShadowSession>, ShadowOperation), SynapseKitError> {
        let session = session_for_rows(rows).ok_or_else(||
            SynapseKitError::InvalidPayload("rows are not this store's shadow mutation session".into()))?;
        let operation = session.participant()?;
        if !session.owner.upgrade().is_some_and(|owner| Arc::ptr_eq(&owner, &self.state)) {
            return Err(session.invalid("shadow mutation session belongs to another vector store"));
        }
        Ok((session, operation))
    }

    pub(super) fn session_registry(rows: &dyn RowStore, model: &str) -> Result<(i64, Option<i64>, String), SynapseKitError> {
        let registry = rows.query("vector_generations", Some(&StoragePredicate::Eq(
            Column::new("vector_generations", "model_id"), TypedValue::Text(model.into()),
        )), &[], Some(1), None).map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let Some(row) = registry.first() else { return Ok((0, None, String::new())) };
        Ok((
            match row.get("serving_generation") { Some(TypedValue::Int(g)) => *g, _ => 0 },
            match row.get("shadow_generation") { Some(TypedValue::Int(g)) => Some(*g), _ => None },
            match row.get("shadow_state") { Some(TypedValue::Text(state)) => state.clone(), _ => String::new() },
        ))
    }
}
