// matrix/refresh/matrix_refresh_worker.rs — the per-estate refresh owner: its
// state, serving tier and lifecycle. `request` and `compute` live in the
// `matrix_refresh_worker/` folder beside this file.

use persistence_kit::*;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex, RwLock,
};

#[cfg(feature = "test-seams")]
use super::RefreshTestSeams;
use super::{MatrixRefreshStatus, MatrixRefreshTicket, Run};
use crate::matrix::MatrixTier;

mod compute;
mod is_closed;
mod request;

struct State {
    active: Option<Arc<Run>>,
    status: MatrixRefreshStatus,
}
pub struct MatrixRefreshWorker {
    storage: Arc<dyn Storage>,
    id: String,
    state: Mutex<State>,
    serving: RwLock<Option<Arc<MatrixTier>>>,
    cancel: AtomicBool,
    frozen: bool,
    /// Observation and parking for tests. Exists only under `test-seams`.
    #[cfg(feature = "test-seams")]
    test_seams: RefreshTestSeams,
}
impl MatrixRefreshWorker {
    pub fn new(
        storage: Arc<dyn Storage>,
        id: String,
        initial: Option<Arc<MatrixTier>>,
        frozen: bool,
    ) -> Arc<Self> {
        Arc::new(Self {
            storage,
            id,
            state: Mutex::new(State {
                active: None,
                status: MatrixRefreshStatus::default(),
            }),
            serving: RwLock::new(initial),
            cancel: AtomicBool::new(false),
            frozen,
            #[cfg(feature = "test-seams")]
            test_seams: RefreshTestSeams::default(),
        })
    }
    /// Test seams for this owner. Exists only under `test-seams`.
    #[cfg(feature = "test-seams")]
    pub fn test_seams(&self) -> &RefreshTestSeams {
        &self.test_seams
    }
    pub fn current(&self) -> Option<Arc<MatrixTier>> {
        self.serving.read().unwrap().clone()
    }
    pub fn status(&self) -> MatrixRefreshStatus {
        self.state.lock().unwrap().status.clone()
    }
    pub fn close(&self) {
        self.cancel.store(true, Ordering::Release);
        let active = self.state.lock().unwrap().active.clone();
        if let Some(run) = active {
            let _ = MatrixRefreshTicket { run }.wait();
        }
    }
}
