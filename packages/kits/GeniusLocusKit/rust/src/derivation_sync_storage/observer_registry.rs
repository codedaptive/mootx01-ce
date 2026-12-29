// derivation_sync_storage/observer_registry.rs — the process-wide observer registry and its driver thread.

use super::ObserverEntry;
use persistence_kit::{StorageError, StorageResult};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

/// Serializes registration and driver exit. `running` remains set while the driver
/// processes entries outside the lock, including callbacks that register more streams.
struct ObserverRegistry { entries: Vec<ObserverEntry>, running: bool }

/// The registry shared by every derived observer in this process.
static OBSERVER_REGISTRY: OnceLock<Mutex<ObserverRegistry>> = OnceLock::new();

/// Returns the lazily initialized process-wide registry.
fn observer_registry() -> &'static Mutex<ObserverRegistry> {
    OBSERVER_REGISTRY.get_or_init(||Mutex::new(ObserverRegistry { entries: Vec::new(), running: false }))
}

/// Registers a stream and starts the named driver under the same lock used by its
/// empty-registry exit decision. A spawn failure returns a storage backend error
/// without registering the entry, setting `running` or poisoning the registry lock.
pub(super) fn register_observer(entry: ObserverEntry) -> StorageResult<()> {
    let mut registry = observer_registry().lock().expect("derivation observer registry lock poisoned");
    if !registry.running {
        std::thread::Builder::new().name("glk-derived-observer".into()).spawn(drive_observers)
            .map_err(|error| StorageError::BackendError {
                underlying: format!("could not start derivation observer driver: {error}"),
            })?;
        registry.running = true;
    }
    registry.entries.push(entry);
    Ok(())
}

/// Processes streams serially without holding the registry lock during storage or
/// reporter calls. A panic in a tick ends only that stream; cleanup is also caught
/// so a panicking abandonment reporter cannot stop other streams or strand `running`.
/// Idle ticks sleep 50 ms without retaining any strong storage owner.
fn drive_observers() {
    loop {
        let entries = {
            let mut registry = observer_registry().lock().expect("derivation observer registry lock poisoned");
            std::mem::take(&mut registry.entries)
        };
        let mut survivors = Vec::with_capacity(entries.len());
        let mut worked = false;
        for mut entry in entries {
            match catch_unwind(AssertUnwindSafe(|| entry.tick())) {
                Ok(Some(entry_worked)) => {
                    worked |= entry_worked;
                    survivors.push(entry);
                },
                Ok(None) | Err(_) => {
                    worked = true;
                    let _ = catch_unwind(AssertUnwindSafe(|| entry.finish()));
                },
            }
        }
        {
            let mut registry = observer_registry().lock().expect("derivation observer registry lock poisoned");
            registry.entries.append(&mut survivors);
            if registry.entries.is_empty() {
                registry.running = false;
                return;
            }
        }
        if !worked { std::thread::sleep(Duration::from_millis(50)); }
    }
}
