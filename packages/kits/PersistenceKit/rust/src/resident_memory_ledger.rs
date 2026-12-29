//! The one process-wide ledger for resident index memory (PERSISTENCEKIT_SPEC
//! I-22a).
//! Kept whole past 150 lines: one type, its private state and its charge methods read in one pass.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

use crate::storage::{physical_memory_bytes, ResidentIndexBudget};

/// One process-wide ledger of resident index memory with one shared cap.
///
/// A resident server can mount several estates, each with its own stores. If
/// every store measured itself against a fraction of RAM, N estates could
/// together claim N times that fraction. Stores that charge
/// [`ResidentMemoryLedger::shared`] before they hold an index in heap together
/// hold at most its cap: the ledger refuses a charge that would take the process
/// total past it. No persistence-kit type charges it; synapse-kit's `VectorStore`
/// charges it for each per-model float index before holding the index in heap.
///
/// Charges are keyed by `(owner, key)`: the owner names the store (for example
/// an estate UUID plus a store name) and the key names the thing held (for
/// example a model id). Re-reserving a key replaces its charge rather than
/// adding to it, so a caller that rebuilds an index does not double-count it.
/// Owners and keys compare by bytes.
#[derive(Debug)]
pub struct ResidentMemoryLedger {
    state: Mutex<LedgerState>,
}

#[derive(Debug, Default)]
struct LedgerState {
    /// `None` means no cap: `Unbounded`, or `SystemFraction` on a host whose
    /// physical memory could not be detected.
    ceiling: Option<u64>,
    charges: HashMap<(String, String), u64>,
    refusals: u64,
}

impl LedgerState {
    /// Sum of the charges whose `(owner, key)` satisfies `include`, saturated
    /// at `u64::MAX`. Totals are summed on demand rather than kept as a running
    /// sum: a saturated running sum cannot be decremented exactly, and the
    /// charge map holds one entry per resident index, so it stays small.
    fn total(&self, include: impl Fn(&(String, String)) -> bool) -> u64 {
        self.charges
            .iter()
            .filter(|(k, _)| include(k))
            .fold(0u64, |acc, (_, v)| acc.saturating_add(*v))
    }

    /// Sum of the charges whose `(owner, key)` satisfies `include`, or `None`
    /// when it overflows `u64`. Admission uses this so an overflowing total is
    /// never read as the saturated `u64::MAX` and admitted at a maximal cap.
    fn checked_total(&self, include: impl Fn(&(String, String)) -> bool) -> Option<u64> {
        self.charges
            .iter()
            .filter(|(k, _)| include(k))
            .try_fold(0u64, |acc, (_, v)| acc.checked_add(*v))
    }
}

static SHARED: OnceLock<ResidentMemoryLedger> = OnceLock::new();

impl ResidentMemoryLedger {
    /// The one ledger for this process.
    ///
    /// Its cap starts at `ResidentIndexBudget::default()`, `SystemFraction(0.25)`
    /// of this host's physical memory: a quarter of RAM is the largest share one
    /// subsystem's caches may claim while the process stays healthy. A host
    /// changes it once at startup with [`ResidentMemoryLedger::configure`].
    pub fn shared() -> &'static ResidentMemoryLedger {
        SHARED.get_or_init(|| {
            ResidentMemoryLedger::new(ResidentIndexBudget::default(), physical_memory_bytes())
        })
    }

    /// Create a ledger whose cap is `budget` resolved against
    /// `physical_memory_bytes` (`None` or `Some(0)` means undetectable).
    ///
    /// Production code uses [`ResidentMemoryLedger::shared`]; separate
    /// instances exist so tests can assert exact numbers without touching the
    /// process-global ledger.
    pub fn new(budget: ResidentIndexBudget, physical_memory_bytes: Option<u64>) -> Self {
        ResidentMemoryLedger {
            state: Mutex::new(LedgerState {
                ceiling: budget.ceiling_bytes(physical_memory_bytes),
                ..LedgerState::default()
            }),
        }
    }

    /// Lock the state. Every mutation changes whole entries, so a panic while
    /// the lock was held cannot leave a partial charge, and a poisoned
    /// lock is recovered rather than propagated: the ledger must keep
    /// answering for every other store in the process.
    fn lock(&self) -> MutexGuard<'_, LedgerState> {
        self.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Replace the cap. Live charges stay; while they exceed a lowered cap a
    /// charge is admitted only if it brings the total within the cap, so a
    /// zero-byte charge under a new key is refused.
    pub fn configure(&self, budget: ResidentIndexBudget, physical_memory_bytes: Option<u64>) {
        let ceiling = budget.ceiling_bytes(physical_memory_bytes);
        self.lock().ceiling = ceiling;
    }

    /// The shared cap in bytes, or `None` when no cap applies.
    pub fn ceiling_bytes(&self) -> Option<u64> {
        self.lock().ceiling
    }

    /// Bytes currently charged by every owner together, saturated at `u64::MAX`.
    pub fn reserved_bytes(&self) -> u64 {
        self.lock().total(|_| true)
    }

    /// How many charges this ledger has refused since it was created.
    pub fn refusal_count(&self) -> u64 {
        self.lock().refusals
    }

    /// Bytes currently charged by `owner`, saturated at `u64::MAX`.
    pub fn reserved_bytes_for(&self, owner: &str) -> u64 {
        self.lock().total(|(o, _)| o == owner)
    }

    /// Charge `bytes` to `(owner, key)` if the process total stays within the
    /// cap.
    ///
    /// The total after the charge counts `bytes` in place of any charge
    /// `(owner, key)` already holds. The charge is admitted when no cap applies
    /// or that total is at most the cap. A total that overflows `u64` exceeds
    /// any cap. Otherwise nothing changes, the refusal is counted, and the
    /// caller must not hold the memory and chooses its own fallback. Returns
    /// `true` when admitted.
    pub fn reserve(&self, owner: &str, key: &str, bytes: u64) -> bool {
        let mut state = self.lock();
        if let Some(cap) = state.ceiling {
            let others = state.checked_total(|(o, k)| !(o == owner && k == key));
            let total = others.and_then(|o| o.checked_add(bytes));
            if total.map_or(true, |total| total > cap) {
                state.refusals += 1;
                return false;
            }
        }
        state.charges.insert((owner.to_string(), key.to_string()), bytes);
        true
    }

    /// Credit back the charge held by `(owner, key)`. Releasing a key that
    /// holds no charge does nothing.
    pub fn release(&self, owner: &str, key: &str) {
        self.lock().charges.remove(&(owner.to_string(), key.to_string()));
    }

    /// Credit back every charge held by `owner`, for example when a store
    /// evicts all its indexes or closes.
    pub fn release_all(&self, owner: &str) {
        self.lock().charges.retain(|(o, _), _| o != owner);
    }
}
