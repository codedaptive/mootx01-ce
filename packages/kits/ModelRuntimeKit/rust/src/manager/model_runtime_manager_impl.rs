// Kept whole past 150 lines: one impl block, which a split must never carve.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Condvar, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;
use crate::{ModelPackageDescriptor, RuntimeFailure, RuntimeHostPolicy, RuntimePriority};
use super::{ClassificationRequest, ExternalRuntimeAllocation, Inner, Lease, Loaded, ModelRuntimeBackend, ModelRuntimeBackendFactory, ModelRuntimeManager, Registration, RuntimeCapability, RuntimeClassification, RuntimeGeneration, RuntimeReservation, RuntimeReserveRequest, RuntimeSession, RuntimeStatus, StructuredGenerationRequest, Waiter, admission_descriptor, admission_shortfall, external_charge, idle_eligible, idle_reaper, idle_victims, now_millis, unload_due, validate_external};

impl ModelRuntimeManager {
    /// Creates a manager with `limit_bytes` as its memory budget and starts its idle-reaper thread, which stops when the manager drops.
    /// Each session carries `host_policy`. Idle unloading applies only to a loaded backend with no live lease or active request that is neither busy nor unloading.
    /// The timeout is `idle_millis` measured from the backend's last use; a negative value counts as zero.
    pub fn new(limit_bytes:i64,host_policy:RuntimeHostPolicy,
        factory:Arc<dyn ModelRuntimeBackendFactory>,idle_millis:i64)->Self {
        let inner=Arc::new(Mutex::new(Inner {
            limit_bytes,registered:BTreeMap::new(),leases:BTreeMap::new(),sessions:BTreeMap::new(),
            loaded:BTreeMap::new(),active:BTreeMap::new(),busy:BTreeSet::new(),
            waiters:Vec::new(),external:BTreeMap::new(),unloading:BTreeSet::new(),
            adapter_charges:BTreeMap::new() }));
        let wake=Arc::new(Condvar::new());
        let shutdown=Arc::new(AtomicBool::new(false));
        let manager=Self { host_policy,idle_millis,factory,
            inner:Arc::clone(&inner),wake:Arc::clone(&wake),shutdown:Arc::clone(&shutdown) };
        std::thread::spawn(move || idle_reaper(inner,wake,shutdown,idle_millis));
        manager
    }
    /// Uses the same lock as admission; refuses to revoke accounted allocations.
    pub fn set_memory_budget(&self,bytes:i64)->Result<(),RuntimeFailure> {
        let mut state=self.inner.lock().unwrap();
        if bytes<=0 || bytes<state.accounted_bytes() {return Err(RuntimeFailure::ResourceDenied);}
        state.limit_bytes=bytes;
        Ok(())
    }
    /// Returns the current memory budget in bytes, as set by `new` or `set_memory_budget`.
    pub fn memory_budget_bytes(&self)->i64 {self.inner.lock().unwrap().limit_bytes}
    /// Registers a package descriptor, unpaused. An identity that fails `validate_identity` returns UnsupportedPackage.
    /// Registering an identical descriptor again is a no-op; a different one under the same package ID returns UnsupportedPackage.
    pub fn register(&self,descriptor:ModelPackageDescriptor)->Result<(),RuntimeFailure> {
        descriptor.validate_identity()?;
        let mut state=self.inner.lock().unwrap();
        if let Some(existing)=state.registered.get(&descriptor.package_id) {
            return if existing.descriptor==descriptor {Ok(())} else {Err(RuntimeFailure::UnsupportedPackage)};
        }
        state.registered.insert(descriptor.package_id.clone(),Registration { descriptor,paused:false });
        Ok(())
    }
    /// Records an external allocation charged in bytes (see `external_charge`). Returns UnsupportedPackage if it fails validation or its ID is already recorded.
    /// Returns ResourceDenied when its charge alone, or its charge plus the bytes already accounted, exceeds the budget; nothing is recorded then.
    pub fn register_external_allocation(&self,allocation:ExternalRuntimeAllocation)->Result<(),RuntimeFailure> {
        validate_external(&allocation)?;
        let mut state=self.inner.lock().unwrap();
        if state.external.contains_key(&allocation.id) {return Err(RuntimeFailure::UnsupportedPackage);}
        let charge=external_charge(&allocation);
        if charge>state.limit_bytes || state.accounted_bytes()>state.limit_bytes-charge {
            return Err(RuntimeFailure::ResourceDenied);
        }
        state.external.insert(allocation.id.clone(),allocation);Ok(())
    }
    /// Replaces the external allocation with the same ID. Returns UnsupportedPackage if it fails validation, the ID is unknown, or the owner ID differs.
    /// A charge increase must fit the budget or ResourceDenied is returned; a decrease or an unchanged charge always succeeds.
    pub fn update_external_allocation(&self,allocation:ExternalRuntimeAllocation)->Result<(),RuntimeFailure> {
        validate_external(&allocation)?;
        let mut state=self.inner.lock().unwrap();
        if state.external.get(&allocation.id).map(|v|&v.owner_id)!=Some(&allocation.owner_id) {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        let old_charge=external_charge(state.external.get(&allocation.id).unwrap());
        let new_charge=external_charge(&allocation);
        if new_charge>old_charge {
            let increase=new_charge-old_charge;
            if increase>state.limit_bytes || state.accounted_bytes()>state.limit_bytes-increase {
                return Err(RuntimeFailure::ResourceDenied);
            }
        }
        state.external.insert(allocation.id.clone(),allocation);Ok(())
    }
    /// Removes the external allocation with `id`. A no-op when no allocation has that ID; the owner is not checked.
    pub fn release_external_allocation(&self,id:&str) {self.inner.lock().unwrap().external.remove(id);}
    pub(crate) fn charge_adapter(&self,id:&str,bytes:i64)->Result<(),RuntimeFailure> {
        let mut state=self.inner.lock().unwrap();
        if id.is_empty() || bytes<=0 || state.adapter_charges.contains_key(id) {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        if bytes>state.limit_bytes || state.accounted_bytes()>state.limit_bytes-bytes {
            return Err(RuntimeFailure::ResourceDenied);
        }
        state.adapter_charges.insert(id.into(),bytes);Ok(())
    }
    pub(crate) fn release_adapter_charge(&self,id:&str) {self.inner.lock().unwrap().adapter_charges.remove(id);}
    /// Pauses or resumes a registered package. Returns UnsupportedPackage when `package_id` is not registered.
    /// A paused package refuses new reservations and new sessions with UnsupportedPackage; existing leases, sessions and requests are not revoked.
    pub fn set_paused(&self,package_id:&str,paused:bool)->Result<(),RuntimeFailure> {
        self.inner.lock().unwrap().registered.get_mut(package_id).ok_or(RuntimeFailure::UnsupportedPackage)?.paused=paused;
        Ok(())
    }
    /// Lists one entry per registered package and supported task kind, in package-ID order. Every entry is `supported` and `configured`.
    /// `lazy_ready` is false and `eligibility_reason` is "paused" for a paused package.
    pub fn capabilities(&self)->Vec<RuntimeCapability> {
        self.inner.lock().unwrap().registered.iter().flat_map(|(id,r)|r.descriptor.supported_task_kinds.iter().map(|task|
            RuntimeCapability { package_id:id.clone(),task_kind:task.clone(),supported:true,
                eligibility_reason:r.paused.then(||"paused".into()),configured:true,lazy_ready:!r.paused }
        )).collect()
    }
    /// Admit `request` against the process budget. When it does not fit, the
    /// idle backends (loaded, no lease, no active request, neither busy nor
    /// unloading) are unloaded least recently used first, only as many as the
    /// request needs: an idle backend's charge is held past its use, and a
    /// request that needs the memory takes precedence over keeping it warm.
    /// When even every idle backend would not make room, nothing is unloaded
    /// and the request is `ResourceDenied`.
    pub fn reserve(&self,request:RuntimeReserveRequest)->Result<RuntimeReservation,RuntimeFailure> {
        let mut state=self.inner.lock().unwrap();
        let mut over_by=admission_shortfall(&state,&request)?;
        if over_by>0 {
            let victims=idle_victims(&state,over_by,&request.package_id);
            if victims.is_empty() { return Err(RuntimeFailure::ResourceDenied); }
            let backends:Vec<_>=victims.into_iter().filter_map(|id|{
                let backend=Arc::clone(&state.loaded.get(&id)?.backend);
                state.unloading.insert(id.clone());
                Some((id,backend))
            }).collect();
            drop(state);
            for (_,backend) in &backends { backend.lock().unwrap().unload(); }
            state=self.inner.lock().unwrap();
            for (id,_) in &backends { state.loaded.remove(id); state.unloading.remove(id); }
            self.wake.notify_all();
            over_by=admission_shortfall(&state,&request)?;
            if over_by>0 { return Err(RuntimeFailure::ResourceDenied); }
        }
        let reservation=RuntimeReservation { lease_id:Uuid::new_v4(),owner_id:request.owner_id,
            package_id:request.package_id,priority:request.priority,reserved_bytes:request.request_bytes,
            deadline_millis:request.deadline_millis };
        state.leases.insert(reservation.lease_id,Lease { reservation:reservation.clone(),sessions:BTreeSet::new() });
        self.wake.notify_all();
        Ok(reservation)
    }
    /// Open a session on `package_id` under `reservation`, loading the backend when it is not resident.
    ///
    /// The reservation must be the live lease for this package and the package registered and not paused.
    /// Assets are validated before the factory loads them and again after, so a file changed during the
    /// load fails with `AssetMismatch`. The factory's `load` returns a `RuntimeFailure`, which is returned
    /// unchanged (Rust has no untyped load error). Fails `ResourceDenied` while the package is unloading,
    /// `UnsupportedPackage` for a stale or mismatched reservation, and `DeadlineExceeded` once the
    /// reservation's deadline has passed.
    pub fn session(&self,package_id:&str,reservation:&RuntimeReservation)->Result<RuntimeSession,RuntimeFailure> {
        let mut state=self.inner.lock().unwrap();
        if state.unloading.contains(package_id) { return Err(RuntimeFailure::ResourceDenied); }
        let lease=state.leases.get(&reservation.lease_id).ok_or(RuntimeFailure::UnsupportedPackage)?;
        if lease.reservation!=*reservation || reservation.package_id!=package_id { return Err(RuntimeFailure::UnsupportedPackage); }
        if reservation.deadline_millis<=now_millis() { return Err(RuntimeFailure::DeadlineExceeded); }
        let entry=state.registered.get(package_id).ok_or(RuntimeFailure::UnsupportedPackage)?;
        if entry.paused { return Err(RuntimeFailure::UnsupportedPackage); }
        if !state.loaded.contains_key(package_id) {
            entry.descriptor.validate_assets()?;
            let mut backend=self.factory.load(&entry.descriptor)?;
            // The files verified above are the files the backend read: a file
            // changed while the backend loaded it fails this second check, and
            // the backend is never used.
            if entry.descriptor.validate_assets().is_err() {
                backend.unload();
                return Err(RuntimeFailure::AssetMismatch);
            }
            state.loaded.insert(package_id.into(),Loaded { backend:Arc::new(Mutex::new(backend)),last_use:now_millis() });
        }
        let session=RuntimeSession { session_id:Uuid::new_v4(),package_id:package_id.into(),host:self.host_policy };
        state.sessions.insert(session.session_id,session.clone());
        state.leases.get_mut(&reservation.lease_id).unwrap().sessions.insert(session.session_id);
        Ok(session)
    }
    fn begin(&self,session:&RuntimeSession,request_id:Uuid,deadline:i64,task:&str)
        ->Result<(Arc<Mutex<Box<dyn ModelRuntimeBackend>>>,Arc<AtomicBool>),RuntimeFailure> {
        let mut state=self.inner.lock().unwrap();
        if deadline<=now_millis() { return Err(RuntimeFailure::DeadlineExceeded); }
        if state.sessions.get(&session.session_id)!=Some(session) { return Err(RuntimeFailure::UnsupportedPackage); }
        if state.active.contains_key(&request_id) {return Err(RuntimeFailure::InferenceFailed);}
        if !state.registered.get(&session.package_id).ok_or(RuntimeFailure::UnsupportedPackage)?.descriptor.supported_task_kinds.contains(task) {
            return Err(RuntimeFailure::UnsupportedPackage);
        }
        let backend=Arc::clone(&state.loaded.get(&session.package_id).ok_or(RuntimeFailure::UnavailableBackend)?.backend);
        let cancelled=Arc::new(AtomicBool::new(false));
        state.active.insert(request_id,(session.package_id.clone(),session.session_id,Arc::clone(&cancelled)));
        let priority=state.leases.values().find(|v|v.sessions.contains(&session.session_id))
            .map(|v|v.reservation.priority).unwrap_or(RuntimePriority::Background);
        if !state.busy.insert(session.package_id.clone()) {
            state.waiters.push(Waiter {package_id:session.package_id.clone(),request_id,priority,granted:false});
            loop {
                if cancelled.load(Ordering::Acquire) {
                    let granted=state.waiters.iter().any(|w|w.request_id==request_id && w.granted);
                    state.waiters.retain(|w|w.request_id!=request_id);
                    if granted {self.finish_locked(&mut state,session,request_id);}
                    else {state.active.remove(&request_id);}
                    return Err(RuntimeFailure::Cancelled);
                }
                if deadline<=now_millis() {
                    let granted=state.waiters.iter().any(|w|w.request_id==request_id && w.granted);
                    state.waiters.retain(|w|w.request_id!=request_id);
                    if granted {self.finish_locked(&mut state,session,request_id);}
                    else {state.active.remove(&request_id);}
                    return Err(RuntimeFailure::DeadlineExceeded);
                }
                if let Some(index)=state.waiters.iter().position(|w|w.request_id==request_id && w.granted) {
                    state.waiters.remove(index);break;
                }
                let millis=(deadline-now_millis()).clamp(1,100) as u64;
                state=self.wake.wait_timeout(state,std::time::Duration::from_millis(millis)).unwrap().0;
            }
        }
        if cancelled.load(Ordering::Acquire) {self.finish_locked(&mut state,session,request_id);return Err(RuntimeFailure::Cancelled);}
        if deadline<=now_millis() {self.finish_locked(&mut state,session,request_id);return Err(RuntimeFailure::DeadlineExceeded);}
        if state.sessions.get(&session.session_id)!=Some(session) {
            self.finish_locked(&mut state,session,request_id);return Err(RuntimeFailure::Cancelled);
        }
        Ok((backend,cancelled))
    }
    fn finish(&self,session:&RuntimeSession,request_id:Uuid) {
        let mut state=self.inner.lock().unwrap();self.finish_locked(&mut state,session,request_id);
    }
    fn finish_locked(&self,state:&mut Inner,session:&RuntimeSession,request_id:Uuid) {
        state.active.remove(&request_id);
        if let Some(loaded)=state.loaded.get_mut(&session.package_id) { loaded.last_use=now_millis(); }
        let next=state.waiters.iter().enumerate().filter(|(_,w)|w.package_id==session.package_id && !w.granted)
            .min_by_key(|(i,w)|(if w.priority==RuntimePriority::Foreground {0}else{1},*i)).map(|(i,_)|i);
        if let Some(index)=next {state.waiters[index].granted=true;self.wake.notify_all();}
        else {state.busy.remove(&session.package_id);}
        self.wake.notify_all();
    }
    pub fn classify(&self,session:&RuntimeSession,request:&ClassificationRequest)->Result<RuntimeClassification,RuntimeFailure> {
        if let Some(descriptor)=admission_descriptor(&self.inner.lock().unwrap(),session,request.deadline_millis,"classification") {
            if request.labels.is_empty() || request.labels.len()>request.limit
                || request.labels.iter().map(|label|&label.id).collect::<BTreeSet<_>>().len()!=request.labels.len() {
                return Err(RuntimeFailure::InferenceFailed);
            }
            if request.text.len()>descriptor.input_limit { return Err(RuntimeFailure::RequestLimitExceeded); }
        }
        let (backend,cancelled)=self.begin(session,request.request_id,request.deadline_millis,"classification")?;
        let result=(|| {
            if cancelled.load(Ordering::Acquire) {return Err(RuntimeFailure::Cancelled);}
            if request.deadline_millis<=now_millis() {return Err(RuntimeFailure::DeadlineExceeded);}
            let output=backend.lock().unwrap().classify(request,&cancelled)?;
            if cancelled.load(Ordering::Acquire) { return Err(RuntimeFailure::Cancelled); }
            if request.deadline_millis<=now_millis() { return Err(RuntimeFailure::DeadlineExceeded); }
            if output.request_id!=request.request_id || output.covered_labels>request.labels.len()
                || output.scores.iter().any(|score|!score.value.is_finite())
                || output.scores.iter().map(|s|&s.label_id).ne(request.labels.iter().take(output.scores.len()).map(|l|&l.id)) {
                return Err(RuntimeFailure::InferenceFailed);
            }
            Ok(output)
        })();
        self.finish(session,request.request_id); result
    }
    pub fn generate(&self,session:&RuntimeSession,request:&StructuredGenerationRequest)->Result<RuntimeGeneration,RuntimeFailure> {
        if let Some(descriptor)=admission_descriptor(&self.inner.lock().unwrap(),session,request.deadline_millis,"structured-generation") {
            if request.maximum_output_tokens==0 || request.maximum_output_tokens>descriptor.output_limit { return Err(RuntimeFailure::InferenceFailed); }
            if request.rendered_input.len()>descriptor.input_limit { return Err(RuntimeFailure::RequestLimitExceeded); }
        }
        let (backend,cancelled)=self.begin(session,request.request_id,request.deadline_millis,"structured-generation")?;
        let result=(|| {
            if cancelled.load(Ordering::Acquire) {return Err(RuntimeFailure::Cancelled);}
            if request.deadline_millis<=now_millis() {return Err(RuntimeFailure::DeadlineExceeded);}
            let output=backend.lock().unwrap().generate(request,&cancelled)?;
            if cancelled.load(Ordering::Acquire) { return Err(RuntimeFailure::Cancelled); }
            if request.deadline_millis<=now_millis() { return Err(RuntimeFailure::DeadlineExceeded); }
            if output.output_tokens.is_some_and(|tokens|tokens>request.maximum_output_tokens) {
                return Err(RuntimeFailure::InferenceFailed);
            }
            Ok(output)
        })();
        self.finish(session,request.request_id); result
    }
    /// Sets the cancelled flag of request `request_id` if it is queued or running. An unknown ID is a no-op.
    /// A queued request returns Cancelled without reaching the backend; a running one sees the flag in its backend call.
    pub fn cancel(&self,request_id:Uuid) {
        if let Some((_,_,flag))=self.inner.lock().unwrap().active.get(&request_id) { flag.store(true,Ordering::Release);self.wake.notify_all(); }
    }
    /// Ends the lease equal to `reservation`, dropping its sessions. A stale or differing reservation is a no-op.
    /// Requests whose session was dropped get their cancelled flag set. No backend is unloaded here; the idle reaper unloads it once it is idle past `idle_millis`.
    pub fn release(&self,reservation:&RuntimeReservation) {
        let mut state=self.inner.lock().unwrap();
        if state.leases.get(&reservation.lease_id).is_some_and(|lease|lease.reservation==*reservation) {
            if let Some(lease)=state.leases.remove(&reservation.lease_id) {
                for id in lease.sessions { state.sessions.remove(&id); }
                for (_,(_,session_id,flag)) in state.active.iter() {
                    if !state.sessions.contains_key(session_id) {flag.store(true,Ordering::Release);}
                }
                self.wake.notify_all();
            }
        }
    }
    /// Unloads every idle backend whose last use is at least `idle_millis` before `now_millis` (epoch millis, as the free `now_millis` returns).
    /// Runs the same routine the idle reaper runs on its own clock.
    pub fn release_idle(&self,now_millis:i64) {
        unload_due(&self.inner,&self.wake,now_millis,self.idle_millis);
    }
    /// Unloads `package_id` now if it is idle (loaded, no lease, no active
    /// request, neither busy nor unloading), keeping its registration, as an idle release
    /// does without waiting out the idle time. A caller that knows a backend
    /// will be needed last calls it, so admission does not unload a backend
    /// needed sooner to make room: the fact-extraction batch unloads its judge
    /// once the batch is done, because the next batch needs the judge last.
    /// Charged until its unload returns, as every unload is. Returns whether
    /// it unloaded.
    pub fn unload_if_idle(&self,package_id:&str)->bool {
        let backend={
            let mut state=self.inner.lock().unwrap();
            let Some(loaded)=state.loaded.get(package_id) else {return false};
            if !idle_eligible(&state,package_id) {return false}
            let backend=Arc::clone(&loaded.backend);
            state.unloading.insert(package_id.to_string());
            backend
        };
        backend.lock().unwrap().unload();
        {
            let mut state=self.inner.lock().unwrap();
            state.loaded.remove(package_id);
            state.unloading.remove(package_id);
        }
        self.wake.notify_all();
        true
    }
    pub fn status(&self,now_millis:i64)->RuntimeStatus {
        let state=self.inner.lock().unwrap();
        let mut resident=0;let mut worker=0;let mut has_resident=false;let mut has_worker=false;
        let mut unobserved_backends=0;
        for (package_id,loaded) in &state.loaded {
            if state.busy.contains(package_id) || state.unloading.contains(package_id) {
                unobserved_backends+=1;
                continue;
            }
            if let Ok(backend)=loaded.backend.try_lock() {
                let sample=backend.observed_memory(now_millis);
                if sample.resident_bytes.is_none() && sample.worker_bytes.is_none() {
                    unobserved_backends+=1;
                    continue;
                }
                has_resident|=sample.resident_bytes.is_some();has_worker|=sample.worker_bytes.is_some();
                resident+=sample.resident_bytes.unwrap_or(0).max(0);
                worker+=sample.worker_bytes.unwrap_or(0).max(0);
            } else {
                unobserved_backends+=1;
            }
        }
        let samples:Vec<_>=state.external.values().filter(|v|v.sampled_at_millis.is_some()).collect();
        RuntimeStatus { loaded_packages:state.loaded.keys().cloned().collect(),physical_copies:state.loaded.len(),
            reserved_bytes:state.accounted_bytes(),observed_resident_bytes:has_resident.then_some(resident),
            observed_worker_bytes:has_worker.then_some(worker),unobserved_backends,queued_requests:state.waiters.len(),
            active_requests:state.active.len()-state.waiters.len(),
            external_estimated_bytes:state.external.values().map(|v|v.estimated_peak_bytes).sum(),
            external_observed_resident_bytes:samples.iter().any(|v|v.observed_resident_bytes.is_some())
                .then(||samples.iter().map(|v|v.observed_resident_bytes.unwrap_or(0)).sum()),
            external_observed_worker_bytes:samples.iter().any(|v|v.observed_worker_bytes.is_some())
                .then(||samples.iter().map(|v|v.observed_worker_bytes.unwrap_or(0)).sum()),
            external_samples_at_millis:samples.iter().filter_map(|v|v.sampled_at_millis).max() }
    }
}
