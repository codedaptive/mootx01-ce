use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use super::{ChipLanes, ChipSlotCount, Job, Lane, ModelComputeUnit, SLOTS_PER_CHIP};

impl ChipLanes {
    /// Three lanes, one thread each.
    pub fn new() -> Self {
        let lanes = ModelComputeUnit::ALL.iter().map(|unit| {
            let (jobs, queue) = channel::<Job>();
            let runner = std::thread::Builder::new().name(format!("mootai-{}", unit.as_str()))
                .spawn(move || { for job in queue { job(); } })
                .expect("a lane thread");
            (*unit, Lane { held: Arc::new(AtomicUsize::new(0)), jobs: Mutex::new(Some(jobs)), runner: Mutex::new(Some(runner)) })
        }).collect();
        Self { lanes }
    }

    fn lane(&self, unit: ModelComputeUnit) -> &Lane {
        &self.lanes.iter().find(|(u, _)| *u == unit).expect("every unit has a lane").1
    }

    /// Run `work` on `unit`'s lane when a slot is free, free the slot, then
    /// hand the result to `deliver` (so what it reports already counts the slot
    /// free). False, and nothing runs, when both slots are held.
    pub fn submit<T: 'static>(&self, unit: ModelComputeUnit, work: impl FnOnce() -> T + Send + 'static,
                              deliver: impl FnOnce(T) + Send + 'static) -> bool {
        let lane = self.lane(unit);
        let admitted = lane.held.try_update(Ordering::AcqRel, Ordering::Acquire, |held| (held < SLOTS_PER_CHIP).then_some(held + 1));
        if admitted.is_err() { return false; }
        let held = Arc::clone(&lane.held);
        let job: Job = Box::new(move || {
            let value = work();
            held.fetch_sub(1, Ordering::AcqRel);
            deliver(value);
        });
        let sent = lane.jobs.lock().unwrap_or_else(|p| p.into_inner()).as_ref().map(|jobs| jobs.send(job).is_ok());
        if sent != Some(true) { lane.held.fetch_sub(1, Ordering::AcqRel); return false; }
        true
    }

    /// Free slots per chip at the call.
    pub fn free(&self) -> ChipSlotCount {
        let free = |unit| (SLOTS_PER_CHIP - self.lane(unit).held.load(Ordering::Acquire)) as u8;
        ChipSlotCount { neural_engine: free(ModelComputeUnit::NeuralEngine), gpu: free(ModelComputeUnit::Gpu),
            cpu: free(ModelComputeUnit::Cpu) }
    }

    /// Run everything submitted, then stop the lanes.
    pub fn finish(&self) {
        for (_, lane) in &self.lanes {
            lane.jobs.lock().unwrap_or_else(|p| p.into_inner()).take();
            if let Some(runner) = lane.runner.lock().unwrap_or_else(|p| p.into_inner()).take() { let _ = runner.join(); }
        }
    }
}
