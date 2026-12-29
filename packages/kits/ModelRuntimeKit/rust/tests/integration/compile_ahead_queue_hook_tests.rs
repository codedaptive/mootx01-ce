// codechi:test zit
use std::sync::{Arc, Mutex, mpsc};
use model_runtime_kit::compile_ahead::{CompileAheadQueue, CompileOutcome, ModelUnitCompile};
use model_runtime_kit::ModelComputeUnit::{Gpu, NeuralEngine};

#[test]
fn on_compiled_delivers_each_result_before_the_next_job_and_removal() {
    let queue = CompileAheadQueue::new();
    let events = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&events);
    queue.on_compiled(move |model, unit, results| {
        observed.lock().unwrap().push((model.to_string(), unit, results.to_vec()));
    });
    let removed = Arc::new(Mutex::new(0));
    let count = Arc::clone(&removed);
    let id = queue.on_compiled(move |_, _, _| *count.lock().unwrap() += 1);
    queue.remove_on_compiled(id);
    let (release, hold) = mpsc::channel();
    let first = ModelUnitCompile { model: "model-a".into(), unit: NeuralEngine, outcome: CompileOutcome::Compiled };
    let second = ModelUnitCompile { model: "model-b".into(), unit: Gpu, outcome: CompileOutcome::AlreadyCompiled };
    let first_result = first.clone();
    queue.enqueue("model-a", NeuralEngine, Box::new(move || { hold.recv().unwrap(); vec![first_result] }));
    let before_second = Arc::clone(&events);
    let second_result = second.clone();
    queue.enqueue("model-b", Gpu, Box::new(move || {
        assert_eq!(before_second.lock().unwrap().len(), 1);
        vec![second_result]
    }));
    release.send(()).unwrap();
    queue.wait_idle();
    assert_eq!(*events.lock().unwrap(), vec![
        ("model-a".into(), NeuralEngine, vec![first]),
        ("model-b".into(), Gpu, vec![second]),
    ]);
    assert_eq!(*removed.lock().unwrap(), 0);
}

#[test]
fn holds_job_for() {
    let queue = Arc::new(CompileAheadQueue::new());
    let events = Arc::new(Mutex::new(Vec::new()));
    let weak = Arc::downgrade(&queue);
    let observed = Arc::clone(&events);
    let runs = Arc::new(Mutex::new(0));
    let hook_runs = Arc::clone(&runs);
    queue.on_compiled(move |model, unit, _| {
        let queue = weak.upgrade().unwrap();
        observed.lock().unwrap().push((model.to_string(), unit, queue.holds_job_for(model)));
        if model == "model-a" && unit == Gpu && *hook_runs.lock().unwrap() == 0 {
            let runs = Arc::clone(&hook_runs);
            queue.enqueue("model-a", Gpu, Box::new(move || {
                *runs.lock().unwrap() += 1;
                Vec::new()
            }));
        }
    });
    let (hook_started, hook_entered) = mpsc::channel();
    let (release_hook, hold_hook) = mpsc::channel();
    let hold_hook = Mutex::new(hold_hook);
    let hook_count = Arc::clone(&runs);
    queue.on_compiled(move |model, unit, _| {
        if model == "model-a" && unit == Gpu && *hook_count.lock().unwrap() == 0 {
            hook_started.send(()).unwrap();
            hold_hook.lock().unwrap().recv().unwrap();
        }
    });
    let (release, hold) = mpsc::channel();
    queue.enqueue("model-a", NeuralEngine, Box::new(move || { hold.recv().unwrap(); Vec::new() }));
    queue.enqueue("model-a", Gpu, Box::new(Vec::new));
    queue.enqueue("model-b", Gpu, Box::new(Vec::new));
    release.send(()).unwrap();
    hook_entered.recv().unwrap();
    let runs_during_hook = *runs.lock().unwrap();
    release_hook.send(()).unwrap();
    queue.wait_idle();
    assert_eq!(runs_during_hook, 0);
    assert_eq!(*events.lock().unwrap(), vec![
        ("model-a".into(), NeuralEngine, true),
        ("model-a".into(), Gpu, false),
        ("model-b".into(), Gpu, false),
        ("model-a".into(), Gpu, false),
    ]);
    assert_eq!(*runs.lock().unwrap(), 1);
    assert!(!queue.holds_job_for("model-a"));
    assert!(!queue.holds_job_for("model-b"));
}
