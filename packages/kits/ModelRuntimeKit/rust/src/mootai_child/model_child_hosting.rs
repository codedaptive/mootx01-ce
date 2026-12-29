use std::sync::atomic::AtomicBool;
use std::time::Duration;
use crate::protocol::{HealthRequest, WorkerRequest};
use super::{MootAIModelChild, MootAIHealth, MootAIHosting};

impl MootAIModelChild {
    pub(super) fn host(&self, change: impl FnOnce(&mut MootAIHosting)) {
        let mut st = self.lock();
        let mut next = st.hosting.clone();
        change(&mut next);
        if next != st.hosting {
            st.hosting = next;
            if st.child.is_some() { st.restart_due = true; }
        }
        self.release(st);
    }

    pub(super) fn health(&self) -> Option<MootAIHealth> {
        if !self.is_running() { return None; }
        let (response, _) = self.exchange(None, None, Duration::from_secs(30), false,
            &|id| WorkerRequest { health: Some(HealthRequest {}), ..WorkerRequest::empty(id) }, &AtomicBool::new(false)).ok()?;
        Some(MootAIHealth { slots: response.slots, load_states: response.load_state.unwrap_or_default(),
            resident_bytes: self.sampled_resident_bytes(None) })
    }

    pub(super) fn add_memory_owner(&self, owner: &str) {
        let mut st = self.lock();
        if !st.memory_owners.iter().any(|known| known == owner) { st.memory_owners.push(owner.into()); }
        self.release(st);
    }

    pub(super) fn remove_memory_owner(&self, owner: &str) {
        let mut st = self.lock();
        st.memory_owners.retain(|known| known != owner);
        self.release(st);
    }

    pub(super) fn resident_bytes(&self, owner: &str) -> Option<i64> { self.sampled_resident_bytes(Some(owner)) }
}
