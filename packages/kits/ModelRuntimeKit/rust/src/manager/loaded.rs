use std::sync::{Arc, Mutex};
use super::ModelRuntimeBackend;

pub(super) struct Loaded { pub(super) backend:Arc<Mutex<Box<dyn ModelRuntimeBackend>>>,pub(super) last_use:i64 }
