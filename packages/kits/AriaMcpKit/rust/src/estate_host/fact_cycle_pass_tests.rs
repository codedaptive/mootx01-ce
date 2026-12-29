// codechi:test zit
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::fact_cycle_pass::fact_cycle_pass;
use super::fact_cycle::FactCycle;
use super::fact_cycle_slot::FactCycleSlot;
use super::record_fact_cycle::record_fact_cycle;
use crate::runtime::FactExtractionCycleError;

#[test]
fn fact_cycle_pass_runs_only_the_current_cycle() {
    for (name, initial_a, replacement, expected, a_runs, b_runs) in [
        ("empty", false, false, None, 0, 0),
        ("replace a with b", true, true, Some(Ok(22)), 0, 1),
        ("clear a", true, false, None, 0, 0),
        ("record b into an empty slot", false, true, Some(Ok(22)), 0, 1),
    ] {
        let slot: FactCycleSlot = Arc::new(Mutex::new(None));
        let a_count = Arc::new(AtomicUsize::new(0));
        let b_count = Arc::new(AtomicUsize::new(0));
        let a: FactCycle = {
            let count = Arc::clone(&a_count);
            Arc::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
                Ok(11)
            })
        };
        let b: FactCycle = {
            let count = Arc::clone(&b_count);
            let slot = Arc::downgrade(&slot);
            Arc::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
                let slot = slot.upgrade().unwrap();
                let _guard = slot.try_lock().map_err(|_| FactExtractionCycleError::Failed("slot locked during cycle".to_owned()))?;
                Ok(22)
            })
        };
        if initial_a {
            record_fact_cycle(&slot, Some(a));
            record_fact_cycle(&slot, if replacement { Some(b) } else { None });
        } else if replacement {
            record_fact_cycle(&slot, Some(b));
        }

        assert_eq!(fact_cycle_pass(&slot), expected, "{name}: result");
        assert_eq!(a_count.load(Ordering::SeqCst), a_runs, "{name}: a runs");
        assert_eq!(b_count.load(Ordering::SeqCst), b_runs, "{name}: b runs");
    }
}
