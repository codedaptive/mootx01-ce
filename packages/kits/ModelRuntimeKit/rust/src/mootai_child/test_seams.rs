use std::process::Child;
use std::sync::{Arc, Mutex};
use super::MootAIChild;

pub fn running_process(child: &MootAIChild, model: &str) -> Option<Arc<Mutex<Child>>> {
    child.model_child(model)?.read(|st| st.child.as_ref().map(|running| Arc::clone(&running.process)))
}
