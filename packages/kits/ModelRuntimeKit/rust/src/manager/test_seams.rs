use std::sync::{Arc, Mutex};
use uuid::Uuid;
use crate::{ModelPackageDescriptor, RuntimeHostPolicy};
use super::{Loaded, ModelRuntimeBackend, ModelRuntimeManager, Registration, RuntimeSession, now_millis};

pub fn seed_registered_session(manager: &ModelRuntimeManager, descriptor: ModelPackageDescriptor,
    backend: Box<dyn ModelRuntimeBackend>) -> RuntimeSession {
    let package_id = descriptor.package_id.clone();
    let session = RuntimeSession {
        session_id: Uuid::new_v4(), package_id: package_id.clone(), host: RuntimeHostPolicy::Worker,
    };
    let mut inner = manager.inner.lock().unwrap();
    inner.registered.insert(package_id.clone(), Registration { descriptor, paused: false });
    inner.sessions.insert(session.session_id, session.clone());
    inner.loaded.insert(package_id, Loaded {
        backend: Arc::new(Mutex::new(backend)), last_use: now_millis(),
    });
    session
}

pub fn mark_busy(manager: &ModelRuntimeManager, package_id: &str) {
    manager.inner.lock().unwrap().busy.insert(package_id.into());
}
