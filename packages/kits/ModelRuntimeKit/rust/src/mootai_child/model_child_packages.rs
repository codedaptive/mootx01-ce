use std::sync::atomic::{AtomicBool, Ordering};
use crate::protocol::{ClassifierUnload, WorkerRequest};
use crate::RuntimeFailure;
use super::{forget, MootAIModelChild, MootAIFailure, State};

impl MootAIModelChild {
    /// Drop `package_id`: unloaded in the child if it runs there. A child left
    /// hosting nothing exits instead. A failed unload ends nothing more: the
    /// next child does not load the package.
    pub(super) fn unload(&self, package_id: &str) {
        let mut st = self.lock();
        let loaded = st.child_packages.contains(package_id);
        forget(&mut st, package_id);
        let stopped = self.stop_if_unused_locked(&mut st);
        let running = st.child.is_some();
        self.release(st);
        if stopped || !loaded || !running { return; }
        let unload = ClassifierUnload { package_id: package_id.into() };
        let _ = self.served(None, None, None, false,
            &|id| WorkerRequest { classifier_unload: Some(unload.clone()), ..WorkerRequest::empty(id) }, &AtomicBool::new(false));
    }

    /// End the child when nothing is hosted or loaded through it any more and
    /// nothing is in flight; whether it was ended.
    pub(super) fn stop_if_unused(&self) -> bool {
        let mut st = self.lock();
        let stopped = self.stop_if_unused_locked(&mut st);
        self.release(st);
        stopped
    }

    pub(super) fn stop_if_unused_locked(&self, st: &mut State) -> bool {
        if !st.packages.is_empty() || !st.hosting.is_empty() || st.child.is_none() || !st.in_flight.is_empty() {
            return false;
        }
        self.stop_child(st);
        true
    }

    pub(super) fn ensure_loaded(&self, package_id: &str, cancelled: &AtomicBool) -> Result<(), MootAIFailure> {
        let mut st = self.lock();
        while st.loading_packages.contains(package_id) {
            if cancelled.load(Ordering::Acquire) {
                self.release(st);
                return Err(MootAIFailure::Runtime(RuntimeFailure::Cancelled));
            }
            st = self.wait(st, Self::POLL);
        }
        let load = match st.packages.get(package_id) {
            Some(load) if !st.child_packages.contains(package_id) => load.clone(),
            _ => { self.release(st); return Ok(()); }
        };
        st.loading_packages.insert(package_id.into());
        self.release(st);
        let result = self.served(Some(package_id), None, None, false,
            &|id| WorkerRequest { classifier_load: Some(load.clone()), ..WorkerRequest::empty(id) }, cancelled);
        let mut st = self.lock();
        st.loading_packages.remove(package_id);
        self.shared.changed.notify_all();
        let outcome = match result {
            Ok((response, serial)) if response.acknowledged_package_id.as_deref() == Some(package_id) => {
                // A load answered by a child that has since been replaced is not in the new one.
                if st.child.as_ref().map(|running| running.serial) == Some(serial) {
                    st.child_packages.insert(package_id.into());
                }
                Ok(())
            }
            Ok(_) => Err(MootAIFailure::MalformedResponse("mootai acknowledged another package".into())),
            Err(failure) => Err(failure),
        };
        self.release(st);
        outcome
    }
}
