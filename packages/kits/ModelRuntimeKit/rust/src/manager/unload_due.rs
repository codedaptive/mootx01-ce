use std::sync::{Arc, Condvar, Mutex};
use super::{Inner, idle_eligible};

pub(super) fn unload_due(inner:&Arc<Mutex<Inner>>,wake:&Arc<Condvar>,now:i64,idle_millis:i64) {
    let due={
        let mut state=inner.lock().unwrap();
        let ids:Vec<_>=state.loaded.iter().filter(|(id,loaded)|
            idle_eligible(&state,id) && now.saturating_sub(loaded.last_use)>=idle_millis.max(0))
            .map(|(id,_)|id.clone()).collect();
        ids.into_iter().filter_map(|id|{
            let backend=Arc::clone(&state.loaded.get(&id)?.backend);
            state.unloading.insert(id.clone());
            Some((id,backend))
        }).collect::<Vec<_>>()
    };
    for (id,backend) in due {
        backend.lock().unwrap().unload();
        let mut state=inner.lock().unwrap();
        state.loaded.remove(&id);
        state.unloading.remove(&id);
        drop(state);
        wake.notify_all();
    }
}
