use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::AtomicBool;
use crate::RuntimeHostPolicy;
use super::{Inner, ModelRuntimeBackendFactory};

pub struct ModelRuntimeManager { pub(super) host_policy:RuntimeHostPolicy,pub(super) idle_millis:i64,
    pub(super) factory:Arc<dyn ModelRuntimeBackendFactory>,pub(super) inner:Arc<Mutex<Inner>>,
    pub(super) wake:Arc<Condvar>,pub(super) shutdown:Arc<AtomicBool> }
