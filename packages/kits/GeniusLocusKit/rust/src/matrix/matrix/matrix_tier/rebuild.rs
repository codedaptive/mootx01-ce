// matrix/matrix/matrix_tier/rebuild.rs — the F/O/C rebuild from the log and the
// in-place, HLC-ordered capture replay it shares with incremental update.
use std::collections::HashMap;
use substrate_types::hlc::HLC;

use crate::audit::{AuditTier, EntryUUID, UnifiedAuditEntry, UnifiedAuditLog, UnifiedAuditValue, UnifiedAuditVerb};
use crate::matrix::{MatrixTier, MatrixValueCoord};

impl MatrixTier {
    /// Rebuild from the unified audit log. Replays in HLC order, bundling by
    /// (tier, row, hlc) so the F and O passes see all of a row's fingerprint
    /// fields together.
    pub fn rebuild(log: &UnifiedAuditLog) -> Self {
        let mut tier = MatrixTier::new();
        Self::apply_capture_entries(&mut tier, log.ordered_entries());
        tier
    }

    /// Apply capture/expunge/withdraw entries to `tier`'s F/O/C state in strict
    /// HLC order, IN PLACE on the passed tier.
    ///
    /// Shared by `rebuild` (fresh tier, all entries) and `incremental_update`
    /// (loaded snapshot, only entries past the cursor). Operating in place is the
    /// load-bearing correctness point for incremental: an expunge/withdraw of a
    /// row captured BEFORE the snapshot lands its `-1` on the existing `+1`.
    ///
    /// Applying ALL events in strict HLC order keeps live_row_count correct and
    /// makes incremental hydration equal a full rebuild: a row is always
    /// captured before it is expunged/withdrawn, so in HLC order the running
    /// count never goes negative and the defensive clamp in `apply_capture`
    /// never fires. F/O are additive so their counts are order-independent;
    /// only the count and the clamp depend on order. At equal HLC, capture and
    /// expunge bundles apply before withdraws (the natural capture→withdraw
    /// order, and deterministic).
    pub(super) fn apply_capture_entries<I>(tier: &mut MatrixTier, entries: I)
    where
        I: IntoIterator<Item = UnifiedAuditEntry>,
    {
        // (tier, row, hlc) bundle key.
        type RowKey = (AuditTier, EntryUUID, HLC);
        let mut bundle: HashMap<RowKey, Vec<(String, u64)>> = HashMap::new();
        let mut value_bundle: HashMap<RowKey, Vec<MatrixValueCoord>> = HashMap::new();
        let mut bundle_sign: HashMap<RowKey, i64> = HashMap::new();
        let mut bundle_order: Vec<RowKey> = Vec::new();
        let mut withdraw_hlcs: Vec<HLC> = Vec::new();

        for entry in entries {
            match entry.verb {
                UnifiedAuditVerb::Capture | UnifiedAuditVerb::Expunge => {
                    let key: RowKey = (entry.tier, entry.row_id, entry.hlc);
                    if !bundle_sign.contains_key(&key) {
                        bundle_order.push(key);
                    }
                    let s = if entry.verb == UnifiedAuditVerb::Capture { 1 } else { -1 };
                    bundle_sign.insert(key, s);
                    match entry.after_value {
                        UnifiedAuditValue::Bitmap(v) => {
                            bundle
                                .entry(key)
                                .or_default()
                                .push((entry.field_path.clone(), v));
                        }
                        other => {
                            value_bundle
                                .entry(key)
                                .or_default()
                                .push(MatrixValueCoord::new(entry.field_path.clone(), other));
                        }
                    }
                }
                UnifiedAuditVerb::Withdraw => {
                    // Soft tombstone: decrements live_row_count without touching
                    // F/O. Collected here and applied in HLC order below — it MUST
                    // run AFTER the captures it follows, and it advances last_hlc.
                    withdraw_hlcs.push(entry.hlc);
                }
                _ => continue,
            }
        }

        // Apply ALL events in strict (hlc, tie) order. Bundles tie before
        // withdraws at equal HLC (tie = first-seen index; withdraw ties offset
        // past every bundle).
        enum Event {
            Bundle(RowKey),
            Withdraw(HLC),
        }
        let mut events: Vec<(HLC, usize, Event)> =
            Vec::with_capacity(bundle_order.len() + withdraw_hlcs.len());
        for (i, key) in bundle_order.iter().enumerate() {
            events.push((key.2, i, Event::Bundle(*key)));
        }
        let withdraw_tie_base = bundle_order.len();
        for (j, h) in withdraw_hlcs.iter().enumerate() {
            events.push((*h, withdraw_tie_base + j, Event::Withdraw(*h)));
        }
        events.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

        for (_, _, ev) in events {
            match ev {
                Event::Bundle(key) => {
                    let sign = *bundle_sign.get(&key).unwrap_or(&1);
                    let bm = bundle.remove(&key).unwrap_or_default();
                    let vs = value_bundle.remove(&key).unwrap_or_default();
                    tier.apply_capture(&bm, &vs, key.2, sign);
                }
                Event::Withdraw(h) => {
                    tier.live_row_count = (tier.live_row_count - 1).max(0);
                    if h > tier.last_hlc {
                        tier.last_hlc = h;
                    }
                }
            }
        }
    }
}
