use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, PoisonError};
use crate::ModelComputeUnit;
use super::{CompileOutcome, ModelUnitCompile};

type Job = Box<dyn FnOnce() -> Vec<ModelUnitCompile> + Send>;
type Hook = Arc<dyn Fn(&str, ModelComputeUnit, &[ModelUnitCompile]) + Send + Sync>;

struct Waiting {
    key: String,
    model: String,
    unit: ModelComputeUnit,
    job: Job,
}

#[derive(Default)]
struct State {
    waiting: VecDeque<Waiting>,
    running: Option<(String, String)>,
    working: bool,
    refused: HashSet<String>,
}

#[derive(Default)]
struct Hooks {
    next: u64,
    registered: Vec<(u64, Hook)>,
}

#[derive(Default)]
struct Inner {
    state: Mutex<State>,
    changed: Condvar,
    hooks: Mutex<Hooks>,
}

#[derive(Default)]
pub struct CompileAheadQueue {
    inner: Arc<Inner>,
}

impl Inner {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn hooks(&self) -> MutexGuard<'_, Hooks> {
        self.hooks.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl CompileAheadQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn shared() -> Arc<CompileAheadQueue> {
        static SHARED: OnceLock<Arc<CompileAheadQueue>> = OnceLock::new();
        Arc::clone(SHARED.get_or_init(|| Arc::new(CompileAheadQueue::new())))
    }

    pub fn enqueue(&self, model: &str, unit: ModelComputeUnit, job: Job) {
        let key = format!("{model}@{}", unit.as_str());
        let mut state = self.inner.lock();
        if state.refused.contains(&key) || state.running.as_ref().is_some_and(|(running, _)| *running == key) || state.waiting.iter().any(|waiting| waiting.key == key) {
            return;
        }
        state.waiting.push_back(Waiting { key, model: model.into(), unit, job });
        if !state.working {
            state.working = true;
            let inner = Arc::clone(&self.inner);
            std::thread::spawn(move || work(&inner));
        }
    }

    pub fn on_compiled(&self, hook: impl Fn(&str, ModelComputeUnit, &[ModelUnitCompile]) + Send + Sync + 'static) -> u64 {
        let mut hooks = self.inner.hooks();
        hooks.next += 1;
        let id = hooks.next;
        hooks.registered.push((id, Arc::new(hook)));
        id
    }

    pub fn remove_on_compiled(&self, id: u64) {
        self.inner.hooks().registered.retain(|(registered, _)| *registered != id);
    }

    pub fn queued(&self) -> Vec<String> {
        let state = self.inner.lock();
        state.running.iter().map(|(key, _)| key.clone()).chain(state.waiting.iter().map(|waiting| waiting.key.clone())).collect()
    }

    pub fn holds_job_for(&self, model: &str) -> bool {
        let state = self.inner.lock();
        state.running.as_ref().is_some_and(|(_, running)| running == model) || state.waiting.iter().any(|waiting| waiting.model == model)
    }

    pub fn wait_idle(&self) {
        let mut state = self.inner.lock();
        while state.working {
            state = self.inner.changed.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

struct Unwind<'a>(&'a Arc<Inner>);

impl Drop for Unwind<'_> {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            return;
        }
        let mut state = self.0.lock();
        state.running = None;
        if state.waiting.is_empty() {
            state.working = false;
        } else {
            let inner = Arc::clone(self.0);
            std::thread::spawn(move || work(&inner));
        }
        self.0.changed.notify_all();
    }
}

fn work(inner: &Arc<Inner>) {
    loop {
        let Waiting { key, model, unit, job } = {
            let mut state = inner.lock();
            let Some(waiting) = state.waiting.pop_front() else {
                state.working = false;
                inner.changed.notify_all();
                return;
            };
            state.running = Some((waiting.key.clone(), waiting.model.clone()));
            waiting
        };
        let _unwind = Unwind(inner);
        let results = job();
        let mut state = inner.lock();
        state.running = None;
        state.refused.extend(results.iter().any(|done| done.model == model && done.unit == unit && matches!(done.outcome, CompileOutcome::Failed(_) | CompileOutcome::BarredByEngineRefusal)).then_some(key));
        drop(state);
        let hooks: Vec<Hook> = inner.hooks().registered.iter().map(|(_, hook)| Arc::clone(hook)).collect();
        for hook in hooks {
            hook(&model, unit, &results);
        }
    }
}
