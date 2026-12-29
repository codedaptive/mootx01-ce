use crate::ModelPackageDescriptor;
use super::{Inner, RuntimeSession, now_millis};

pub(super) fn admission_descriptor(state:&Inner,session:&RuntimeSession,deadline:i64,task:&str)->Option<ModelPackageDescriptor> {
    if deadline<=now_millis() || state.sessions.get(&session.session_id)!=Some(session) { return None; }
    let descriptor=&state.registered.get(&session.package_id)?.descriptor;
    (descriptor.supported_task_kinds.contains(task) && state.loaded.contains_key(&session.package_id)).then(||descriptor.clone())
}
