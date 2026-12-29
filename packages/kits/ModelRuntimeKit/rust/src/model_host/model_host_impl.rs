// Kept whole past 150 lines: one impl block, which a split must never carve.
use std::any::Any;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use crate::{ModelPackageDescriptor, ModelRuntimeBackend, process_policy};
use crate::process_policy::EngineRefusalRule;
use super::{BackendLoader, ChipLanes, Flight, Flights, HostState, HostedPlacement, HostedTextKind, Leader, ModelComputeUnit, ModelHost, ModelHostError, ModelHostLoaders, ModelLoadState, ModelLoadStatus, Settled, failure_status, join_flight, join_flight_until, kept, placement_status};

impl ModelHost {
    /// A host over `loaders`, holding no model yet.
    pub fn new(loaders: ModelHostLoaders) -> Self {
        Self { lanes: ChipLanes::new(), loaders, state: Arc::new(Mutex::new(HostState::default())),
            registrations: Mutex::new(Vec::new()) }
    }

    /// The process rules a model host runs under: an engine refusal ends the
    /// load and nothing loads on the GPU after it, and `gpu_first` start at
    /// the GPU. Call once, before the first load.
    pub fn adopt_process_rules(gpu_first: impl IntoIterator<Item = String>) {
        process_policy::set_engine_refusal_rule(EngineRefusalRule::Wait);
        process_policy::set_gpu_first_models(gpu_first.into_iter().collect());
    }

    pub fn adopt_start_unit(unit: Option<ModelComputeUnit>) {
        process_policy::set_start_unit(unit);
    }

    /// The loaders this host builds models with; the mootai wire reads the
    /// registered operations here.
    pub fn loaders(&self) -> &ModelHostLoaders {
        &self.loaders
    }

    pub(super) fn state(&self) -> std::sync::MutexGuard<'_, HostState> {
        self.state.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub fn starting_unit(&self, model: &str, preferring: ModelComputeUnit) -> ModelComputeUnit {
        process_policy::start_unit_for(model, None, preferring)
    }

    /// The unit `model`'s requests run on: where it loaded, else where its
    /// load starts; `None` while it is waiting or off.
    pub fn unit_for(&self, model: &str, preferring: ModelComputeUnit) -> Option<ModelComputeUnit> {
        match self.state().states.get(model) {
            None => Some(self.starting_unit(model, preferring)),
            Some(status) => match status.state {
                ModelLoadState::Running | ModelLoadState::RunningLower =>
                    Some(status.unit.unwrap_or_else(|| self.starting_unit(model, preferring))),
                ModelLoadState::Waiting | ModelLoadState::Off => None,
            },
        }
    }

    /// The load state of every model asked for, by model name.
    pub fn load_states(&self) -> Vec<ModelLoadStatus> {
        self.state().states.values().cloned().collect()
    }

    /// `texts` through span encoder `model`, loaded on first use. Concurrent first
    /// calls share one load.
    pub fn encode(&self, model: &str, kind: HostedTextKind, texts: &[String]) -> Result<Vec<Vec<f32>>, ModelHostError> {
        let encoder = self.single_flight(model, |state| &mut state.encoding,
            |state| state.encoders.get(model).cloned(),
            || {
                let load = self.loaders.span_encoders.get(model).ok_or_else(|| self.not_hosted(model))?;
                self.require_available(model)?;
                Ok(load)
            },
            false,
            |load| {
                let encoder = load(model, self.starting_unit(model, ModelComputeUnit::NeuralEngine))?;
                self.state().encoders.insert(model.into(), Arc::clone(&encoder));
                self.record_placement(model, encoder.hosted_placement());
                Ok(encoder)
            },
            kept)?;
        encoder.encode(texts, kind).inspect_err(|failure| self.refused_on_run(model, failure))
    }

    /// `passages` scored against `query` by pair scorer `model`, loaded on first use.
    /// Concurrent first calls share one load.
    pub fn score(&self, model: &str, query: &str, passages: &[String]) -> Result<Vec<f32>, ModelHostError> {
        let scorer = self.single_flight(model, |state| &mut state.scoring,
            |state| state.scorers.get(model).cloned(),
            || {
                let load = self.loaders.pair_scorers.get(model).ok_or_else(|| self.not_hosted(model))?;
                self.require_available(model)?;
                Ok(load)
            },
            false,
            |load| {
                let scorer = load(model, self.starting_unit(model, ModelComputeUnit::NeuralEngine))?;
                self.state().scorers.insert(model.into(), Arc::clone(&scorer));
                self.record_placement(model, scorer.hosted_placement());
                Ok(scorer)
            },
            kept)?;
        scorer.score(query, passages).inspect_err(|failure| self.refused_on_run(model, failure))
    }

    pub fn load_backend(&self, descriptor: &ModelPackageDescriptor, judge_template_sha256: Option<&str>)
        -> Result<(), ModelHostError> {
        descriptor.validate_identity().map_err(|_| ModelHostError::Failed("unsupportedPackage".into()))?;
        let package_id = descriptor.package_id.as_str();
        self.single_flight(package_id, |state| &mut state.loading_backends,
            |state| state.backends.contains_key(package_id).then_some(()),
            || self.backend_precheck(descriptor),
            true,
            |load| load(descriptor, judge_template_sha256)
                .map(|(backend, placement)| (backend, placement_status(package_id, placement))),
            |state, epoch, outcome| {
                if state.is_discarded(package_id, epoch) {
                    return Settled { outcome: Err(ModelHostError::Unloaded(package_id.into())),
                        orphan: outcome.ok().map(|(backend, _)| backend) };
                }
                let outcome = outcome.map(|(backend, status)| {
                    state.backends.insert(package_id.into(), Arc::new(Mutex::new(backend)));
                    state.record(package_id, status);
                });
                Settled { outcome, orphan: None }
            })
    }

    /// `run` on `package_id`'s loaded backend, lent under its lock; `None` when
    /// the package is not loaded.
    pub fn with_backend<R>(&self, package_id: &str, run: impl FnOnce(&mut dyn ModelRuntimeBackend) -> R) -> Option<R> {
        let backend = self.state().backends.get(package_id).cloned()?;
        let mut backend = backend.lock().unwrap_or_else(|p| p.into_inner());
        Some(run(backend.as_mut()))
    }

    /// Unload `package_id`'s backend and forget its state, and discard its backend
    /// load in flight, on the terms of `unload_all_within`: the discarded load stores and
    /// records nothing, unloads what it produced, and fails its callers, and every
    /// call that joins it before it ends, with `Unloaded`. Returns without waiting
    /// for that load; the package loads again on a call made after it ends. Other
    /// packages' backends and loads are untouched.
    pub fn unload_backend(&self, package_id: &str) {
        let removed = {
            let mut state = self.state();
            state.backend_epoch += 1;
            let mark = state.backend_epoch;
            state.backend_discards.insert(package_id.into(), mark);
            state.states.remove(package_id);
            state.landed.remove(package_id);
            state.compile_waits.remove(package_id);
            state.backends.remove(package_id)
        };
        if let Some(backend) = removed { backend.lock().unwrap_or_else(|p| p.into_inner()).unload(); }
    }

    /// A model whose requests the host does not know (the fact chain's Tiny
    /// extractor), built by `make` on first use. Concurrent first calls share one
    /// `make`, and every caller gets the same instance. Its load state is what its
    /// owner reports (`record_placement`, `record_failure`).
    ///
    /// One hosted value per model, of the type its first load built. A request for
    /// another type fails with `Failed("<model>: hosted as another type")` when it is
    /// answered from that value, stored or in flight: the type is checked by `downcast`
    /// to `M`, which matches the exact type only. In both cases `make` is not called and
    /// nothing is recorded. A joiner of a first load that fails gets that load's failure.
    pub fn hosted_model<M: Send + Sync + 'static>(&self, model: &str, make: impl FnOnce() -> Result<M, ModelHostError>)
        -> Result<Arc<M>, ModelHostError> {
        let hosted = self.single_flight(model, |state| &mut state.loading_hosted,
            |state| state.hosted.get(model).cloned(),
            || self.require_available(model),
            false,
            |()| {
                let made: Arc<dyn Any + Send + Sync> = Arc::new(make()?);
                self.state().hosted.insert(model.into(), Arc::clone(&made));
                Ok(made)
            },
            kept)?;
        hosted.downcast::<M>().map_err(|_| ModelHostError::Failed(format!("{model}: hosted as another type")))
    }

    /// Record where `model` loaded: running, or running lower when off the
    /// unit it prefers or started GPU-first.
    pub fn record_placement(&self, model: &str, placement: Option<HostedPlacement>) {
        let status = placement_status(model, placement);
        self.state().record(model, status);
    }

    pub fn record_failure(&self, model: &str, failure: &ModelHostError) {
        let status = failure_status(model, failure);
        match failure {
            ModelHostError::Unavailable { state: ModelLoadState::Waiting, .. } => self.state().record_compile_wait(model, status),
            _ => self.state().record(model, status),
        }
    }

    /// Unload every backend the host holds and forget its state, and discard every
    /// backend load in flight: a discarded load stores and records nothing, unloads
    /// what it produced, and fails its callers with `Unloaded` (one whose precheck
    /// refused ends with that refusal instead). Waits for those loads
    /// to end, for at most `deadline` from the call; a load still running then is
    /// abandoned, and its package id is returned (sorted ascending; empty when every
    /// discarded load ended in time). An abandoned load stays discarded, so it stores
    /// nothing whenever it ends. A load that starts after the call is not discarded;
    /// a call that joins a discarded load before it ends gets `Unloaded` too. The
    /// wait is on the monotonic clock (`Instant`) and nothing it measures is stored;
    /// a deadline past what `Instant` can represent (`Duration::MAX`) waits without bound.
    pub fn unload_all_within(&self, deadline: Duration) -> Vec<String> {
        // Taken before any unload, so the stored backends' unloads count against it.
        // `checked_add`: `Instant + Duration` panics on overflow; `None` waits without bound.
        let until = Instant::now().checked_add(deadline);
        let (backends, discarded) = {
            let mut state = self.state();
            // The bump, the marks, the drain and the snapshot share one lock: every
            // load listed before the bump captured an older epoch than its mark, and
            // every later load captures the new one.
            state.backend_epoch += 1;
            let mark = state.backend_epoch;
            let backends: Vec<_> = state.backends.drain().collect();
            for (package_id, _) in &backends {
                state.states.remove(package_id);
                state.landed.remove(package_id);
                state.compile_waits.remove(package_id);
            }
            let mut discarded: Vec<(String, Flight<()>)> = state.loading_backends.iter()
                .map(|(package_id, flight)| (package_id.clone(), Arc::clone(flight))).collect();
            for (package_id, _) in &discarded { state.backend_discards.insert(package_id.clone(), mark); }
            discarded.sort_by(|a, b| a.0.cmp(&b.0));
            (backends, discarded)
        };
        for (_, backend) in backends { backend.lock().unwrap_or_else(|p| p.into_inner()).unload(); }
        // Waits with no host lock held, as a joiner does, for each flight to publish.
        // A discarded load past its precheck ends `Unloaded`; one whose precheck
        // refused ends with that refusal. `discarded` is sorted, so the abandoned
        // ids come out sorted.
        discarded.into_iter()
            .filter(|(_, flight)| !join_flight_until(flight, until))
            .map(|(package_id, _)| package_id)
            .collect()
    }

    /// A run the Neural Engine refused (a shape first used after the load):
    /// the model is dropped and waits, like a load the engine refused.
    fn refused_on_run(&self, model: &str, failure: &ModelHostError) {
        if !matches!(failure, ModelHostError::EngineRefused { .. }) { return; }
        let mut state = self.state();
        state.encoders.remove(model);
        state.scorers.remove(model);
        drop(state);
        self.record_failure(model, failure);
    }

    /// The one load of `model` that concurrent first calls share, listed in
    /// `flights`, the map of this kind. A stored value is returned as it is. A
    /// load of `model` already in flight is joined, and its outcome returned.
    /// Otherwise this caller leads: it lists the flight under the same lock that
    /// found none, runs `precheck` (the loader lookup and the availability check)
    /// and `load` (which builds the model) with no lock held, then settles under
    /// one host lock: `settle` gets the outcome and the backend epoch captured as
    /// the flight was listed (a backend load stores itself there), a failure other
    /// than `Unloaded` is recorded, and the flight is unlisted. A precheck refusal
    /// skips `load` and `settle`: the flight ends with the refusal, recording
    /// nothing more, and is unlisted. `discardable` says
    /// whether the backend discard marks apply to this kind (backends only); a
    /// discarded load that panics records nothing. A loader that calls back into
    /// the host for its own key joins its own flight and waits forever.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn single_flight<T: Clone, L, P>(
        &self,
        model: &str,
        flights: fn(&mut HostState) -> &mut Flights<T>,
        stored: impl Fn(&HostState) -> Option<T>,
        precheck: impl FnOnce() -> Result<L, ModelHostError>,
        discardable: bool,
        load: impl FnOnce(L) -> Result<P, ModelHostError>,
        settle: impl FnOnce(&mut HostState, u64, Result<P, ModelHostError>) -> Settled<T>,
    ) -> Result<T, ModelHostError> {
        // The stored check, the joined check, the listing and the epoch capture share
        // one lock, so exactly one caller finds the flight absent and leads, and
        // `unload_all_within` and `unload_backend` see each listed flight with the epoch it captured.
        let (flight, epoch) = {
            let mut state = self.state();
            if let Some(value) = stored(&*state) { return Ok(value); }
            let joined = flights(&mut *state).get(model).cloned();
            if let Some(flight) = joined {
                drop(state);
                return join_flight(&flight);
            }
            let flight: Flight<T> = Arc::new((Mutex::new(None), Condvar::new()));
            flights(&mut *state).insert(model.into(), Arc::clone(&flight));
            (flight, state.backend_epoch)
        };
        let leader = Leader { host: self, model, flights, flight, epoch, discardable, armed: true };
        let loader = match precheck() {
            Ok(loader) => loader,
            // A refusal records nothing here: a missing loader is recorded `Off` by the
            // lookup (`not_hosted`), and the availability check refuses a state already recorded.
            Err(refusal) => return leader.finish(|_, _| Settled { outcome: Err(refusal), orphan: None }),
        };
        let built = load(loader);
        leader.finish(|state, epoch| {
            let settled = settle(state, epoch, built);
            // A discarded load records no state: the package loads again.
            match &settled.outcome {
                Err(ModelHostError::Unloaded(_)) | Ok(_) => {}
                Err(failure @ ModelHostError::Unavailable { state: ModelLoadState::Waiting, .. }) =>
                    state.record_compile_wait(model, failure_status(model, failure)),
                Err(failure) => state.record(model, failure_status(model, failure)),
            }
            settled
        })
    }

    pub(super) fn backend_precheck(&self, descriptor: &ModelPackageDescriptor) -> Result<&BackendLoader, ModelHostError> {
        let load = self.loaders.backend_loader_for(descriptor).ok_or_else(|| self.not_hosted(&descriptor.package_id))?;
        self.require_available(&descriptor.package_id)?;
        Ok(load)
    }

    fn require_available(&self, model: &str) -> Result<(), ModelHostError> {
        match self.state().states.get(model) {
            Some(status) if matches!(status.state, ModelLoadState::Waiting | ModelLoadState::Off) =>
                Err(ModelHostError::Unavailable { model: model.into(), state: status.state, reason: status.reason.clone() }),
            _ => Ok(()),
        }
    }

    fn not_hosted(&self, model: &str) -> ModelHostError {
        let failure = ModelHostError::NotHosted(model.into());
        self.record_failure(model, &failure);
        failure
    }
}
