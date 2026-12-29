//! `PairRollback`: one change's rollback record in `fold_mutations`, and the
//! test-seam counter of the entries it held.

use std::collections::BTreeMap;

use super::WingLexiconError;

type Pairs = BTreeMap<String, BTreeMap<String, u64>>;

/// One change's rollback record in `fold_mutations`. Every write the change
/// makes to the stored pairs goes through it, and it keeps only what that
/// change wrote, so saving and replaying it costs the change's own pairs,
/// never the whole stored state.
#[derive(Default)]
pub(super) struct PairRollback {
    /// Each written entry's value at the change's start (`None`: absent).
    pub(super) entries: BTreeMap<(String, String), Option<u64>>,
    /// Whether each written term's inner map existed at the change's start.
    terms: BTreeMap<String, bool>,
}
impl PairRollback {
    /// Sets one entry (`None` removes it, and removes its term once the term's
    /// inner map is empty), saving the first-seen old value first.
    fn write(&mut self, pairs: &mut Pairs, term: &str, context: &str, value: Option<u64>) {
        self.terms.entry(term.to_owned()).or_insert_with(|| pairs.contains_key(term));
        let inner = pairs.entry(term.to_owned()).or_default();
        self.entries.entry((term.to_owned(), context.to_owned())).or_insert_with(|| inner.get(context).copied());
        match value {
            Some(value) => { inner.insert(context.to_owned(), value); }
            None => { inner.remove(context); if inner.is_empty() { pairs.remove(term); } }
        }
    }
    /// Subtracts `old` entry by entry; an entry that reaches 0 is removed.
    /// Returns false when any entry is absent or smaller than its value.
    pub(super) fn subtract(&mut self, pairs: &mut Pairs, old: &Pairs) -> bool {
        let mut complete = true;
        for (term, contexts) in old {
            for (context, value) in contexts {
                match pairs.get(term).and_then(|inner| inner.get(context)).copied() {
                    Some(existing) if existing >= *value =>
                        self.write(pairs, term, context, (existing > *value).then(|| existing - value)),
                    _ => complete = false,
                }
            }
        }
        complete
    }
    /// Adds `delta` entry by entry; an overflow is `WorkLimit`, leaving the
    /// entries already written in the record.
    pub(super) fn add(&mut self, pairs: &mut Pairs, delta: &Pairs) -> Result<(), WingLexiconError> {
        for (term, contexts) in delta {
            for (context, value) in contexts {
                let existing = pairs.get(term).and_then(|inner| inner.get(context)).copied().unwrap_or(0);
                let sum = existing.checked_add(*value).ok_or(WingLexiconError::WorkLimit)?;
                self.write(pairs, term, context, Some(sum));
            }
        }
        Ok(())
    }
    /// Puts back every recorded entry and term, so `pairs` equals its value at
    /// the change's start: an inner map that existed then (even empty) is
    /// restored, and one that did not is removed.
    pub(super) fn restore(self, pairs: &mut Pairs) {
        for ((term, context), value) in self.entries {
            match value {
                Some(value) => { pairs.entry(term).or_default().insert(context, value); }
                None => { if let Some(inner) = pairs.get_mut(&term) { inner.remove(&context); } }
            }
        }
        for (term, existed) in self.terms {
            if existed { pairs.entry(term).or_default(); } else { pairs.remove(&term); }
        }
    }
}
#[cfg(feature = "test-seams")]
thread_local! {
    /// Test seam for the per-change fold cost guard: pair entries held in the
    /// rollback records `fold_mutations` built on this thread (one count per
    /// applied change), so a test sees the work a change's restore costs.
    pub(super) static FOLD_PAIR_ENTRIES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Adds `entries` to the fold cost counter (the counter exists only with the
/// `test-seams` feature).
#[cfg(feature = "test-seams")]
pub(super) fn record_fold_pair_entries(entries: usize) {
    FOLD_PAIR_ENTRIES.with(|count| count.set(count.get() + entries as u64));
}
