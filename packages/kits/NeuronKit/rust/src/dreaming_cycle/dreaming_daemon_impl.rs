// dreaming_cycle/dreaming_daemon_impl.rs
//
// Inherent impl of `DreamingDaemon`, with its private helpers `AGENT_NAME`, `DIARY_WING`.
// Over 150 lines: one impl block kept whole (S-551 item 4): its methods call 4 private methods defined in it
// (growth_trigger, run_growth_gate, report_theta_outcome, report_hnsw_outcome) and read the private constants
// AGENT_NAME and DIARY_WING, so splitting it would widen each to pub(super).

use std::collections::{BTreeMap, BTreeSet};
use intellectus_lib::{report, StatSample};
use crate::dreaming_decision::{self, candidate_key};
use crate::recall_window_bound::recall_window_bound;
use crate::rem_cycle_table::RemCycleKind;
use crate::solver_bandit::{DreamingTriggerMode, SolverBandit};

use super::{
    ProposeFrameOut, DreamTunnelPair, DreamingDiaryEntry, DreamingCycleReport, DreamingPolicy,
    DreamingDaemonState, DreamingSubstrateReader, RewardSource, DreamingProposalSink,
    RECALL_TRACE_RETENTION_DAYS, CorpusGrowthProbe, DreamingError,
    AUTO_REINDEX_VOCAB_GROWTH_FRACTION, AUTO_REINDEX_VOCAB_GROWTH_FLOOR, ThetaBasisRetrainHook,
    DreamingDaemon,
};
use super::alpha_suppressed_keys::alpha_suppressed_keys;
use super::theta_suppressed_keys::theta_suppressed_keys;
use super::pair_last_seen;
use super::settle_proposed_keys::settle_proposed_keys;

const AGENT_NAME: &str = "dreaming-daemon";

const DIARY_WING: &str = "wing_dreaming-daemon";

impl DreamingDaemon {
    /// Construct a daemon with the given policy and timer trigger mode.
    /// Auto-reindex is disabled (no growth probe).
    pub fn new(policy: DreamingPolicy) -> Self {
        Self::with_trigger_mode(policy, DreamingTriggerMode::Timer)
    }

    /// Construct a daemon with an explicit trigger mode. Auto-reindex disabled.
    /// Prefer `new` for `.timer`-mode daemons; use this when the bandit has
    /// selected a non-default mode.
    pub fn with_trigger_mode(policy: DreamingPolicy, trigger_mode: DreamingTriggerMode) -> Self {
        Self {
            policy,
            trigger_mode,
            bandit: SolverBandit::default(),
            consolidated: BTreeMap::new(),
            co_recall_counts: BTreeMap::new(),
            proposed_keys: BTreeSet::new(),
            cycle_count: 0,
            last_timer_fire_epoch_secs: None,
            last_reindex_vocab: -1, // sentinel: not yet initialised
            reindex_vocab_growth_fraction: AUTO_REINDEX_VOCAB_GROWTH_FRACTION,
            reindex_vocab_growth_floor: AUTO_REINDEX_VOCAB_GROWTH_FLOOR,
            last_theta_run_epoch_secs: None,
            last_beta_run_epoch_secs: None,
            last_omega_run_epoch_secs: None,
            last_co_recalled_epoch_secs: BTreeMap::new(),
        }
    }

    /// Export the daemon's across-cycle state for persistence.
    /// `proposed_keys` is emitted sorted (BTreeSet iterates in order) so the
    /// serialized value is byte-stable.
    pub fn daemon_state(&self) -> DreamingDaemonState {
        DreamingDaemonState {
            last_timer_fire_epoch_secs: self.last_timer_fire_epoch_secs,
            proposed_keys: self.proposed_keys.iter().cloned().collect(),
            last_reindex_vocab: self.last_reindex_vocab,
            consolidated: self.consolidated.clone(),
            cycle_count: self.cycle_count,
            co_recall_counts: self.co_recall_counts.clone(),
            last_theta_run_epoch_secs: self.last_theta_run_epoch_secs,
            last_beta_run_epoch_secs: self.last_beta_run_epoch_secs,
            last_omega_run_epoch_secs: self.last_omega_run_epoch_secs,
            last_co_recalled_epoch_secs: self.last_co_recalled_epoch_secs.clone(),
        }
    }

    /// The current bandit state. Exposed so the host (governor) can persist it
    /// after each cycle.
    pub fn current_bandit(&self) -> SolverBandit {
        self.bandit.clone()
    }

    /// Restore the bandit state from persistence. Called once at governor
    /// construction so a restart resumes the learned trigger-mode posterior.
    pub fn set_bandit(&mut self, bandit: SolverBandit) {
        self.bandit = bandit;
    }

    /// Restore the daemon's across-cycle state from persistence.
    /// Called once at governor construction so a restart resumes the prior run's
    /// idempotency/cycle memory.
    pub fn restore_state(&mut self, state: DreamingDaemonState) {
        self.last_timer_fire_epoch_secs = state.last_timer_fire_epoch_secs;
        self.proposed_keys = state.proposed_keys.into_iter().collect();
        self.last_reindex_vocab = state.last_reindex_vocab;
        self.consolidated = state.consolidated;
        self.cycle_count = state.cycle_count;
        self.co_recall_counts = state.co_recall_counts;
        // Restore the periodic-cycle last-run timestamps so THETA/BETA/OMEGA
        // cadences gate correctly after a restart.
        self.last_theta_run_epoch_secs = state.last_theta_run_epoch_secs;
        self.last_beta_run_epoch_secs = state.last_beta_run_epoch_secs;
        self.last_omega_run_epoch_secs = state.last_omega_run_epoch_secs;
        self.last_co_recalled_epoch_secs = state.last_co_recalled_epoch_secs;
    }

    /// Override the auto-reindex vocab-growth fraction. Use when the default 10%
    /// is inappropriate for the estate's vocabulary-drift rate.
    pub fn set_reindex_vocab_growth_fraction(&mut self, fraction: f64) {
        self.reindex_vocab_growth_fraction = fraction;
    }

    /// Override the auto-reindex vocab-growth floor (absolute new-term minimum).
    pub fn set_reindex_vocab_growth_floor(&mut self, floor: i64) {
        self.reindex_vocab_growth_floor = floor;
    }

    /// Increment the co-recall count for the canonical pair (a, b) by 1.
    ///
    /// The pair is canonicalized order-independently: whichever endpoint sorts
    /// lower lexicographically is placed first, so `bump_co_recall("x", "y", t)`
    /// and `bump_co_recall("y", "x", t)` update the same counter. The key format
    /// is `"min|max"`, identical to `candidate_key` in `dreaming_decision`.
    ///
    /// Each call is one increment; the caller (dreaming drain) is responsible for
    /// calling once per distinct recall event, not once per pair per cycle.
    /// It also records `now_epoch_secs` as the pair's last co-recall time
    /// (the latest call wins), which REM-BETA's age prune reads (S-623).
    pub fn bump_co_recall(&mut self, a: &str, b: &str, now_epoch_secs: f64) {
        let key = candidate_key(a, b);
        self.last_co_recalled_epoch_secs.insert(key.clone(), now_epoch_secs);
        *self.co_recall_counts.entry(key).or_insert(0) += 1;
    }

    /// Return the co-recall count for the canonical pair (a, b).
    ///
    /// Returns 0 when the pair has not been co-recalled yet. The lookup is
    /// order-independent: `co_recall_count("x", "y")` and
    /// `co_recall_count("y", "x")` return the same value. Consumed by the
    /// dreaming drain (not this module) for the `min_attempts` gate.
    pub fn co_recall_count(&self, a: &str, b: &str) -> u64 {
        let key = candidate_key(a, b);
        self.co_recall_counts.get(&key).copied().unwrap_or(0)
    }

    /// Interval-gated pump — the timer-path entry point for the resident loop.
    ///
    /// - **`.timer`** and **`.hybrid`**: fires when `tick_interval_ms` has
    ///   elapsed since the last TIMER fire, or on the first call (no prior
    ///   timer fire). Sets `last_timer_fire_epoch_secs` on fire.
    /// - **`.event`**: returns `None` unconditionally — the timer path is
    ///   inactive for event mode. Use `pump_on_event` instead.
    ///
    /// The caller-owned `session_id` is passed unchanged to both audit markers.
    /// DETERMINISM: `now_epoch_secs` is injected by the caller. The daemon
    /// never reads `SystemTime::now()`.
    pub fn pump<R, Q, S>(
        &mut self,
        now_epoch_secs: f64,
        session_id: &str,
        reader: &R,
        reward_source: &Q,
        sink: &mut S,
    ) -> Option<DreamingCycleReport>
    where
        R: DreamingSubstrateReader,
        Q: RewardSource,
        S: DreamingProposalSink,
    {
        // `.event` mode: timer path is inactive — returning None here ensures
        // the mode is not an alias for `.timer`.
        if self.trigger_mode == DreamingTriggerMode::Event {
            return None;
        }

        // Gate: fire if this is the first timer call or the interval has elapsed.
        let interval_secs = self.policy.tick_interval_ms as f64 / 1000.0;
        let should_fire = match self.last_timer_fire_epoch_secs {
            None => true, // first timer call always fires
            Some(last) => (now_epoch_secs - last) >= interval_secs,
        };
        if !should_fire {
            return None;
        }
        let report = self.run_cycle(now_epoch_secs, session_id, reader, reward_source, sink);
        // Update the timer baseline AFTER a successful timer fire; event-path
        // fires do NOT update this field.
        self.last_timer_fire_epoch_secs = Some(now_epoch_secs);
        Some(report)
    }

    /// Run one entry of the REM dispatch table: the single-entry dispatcher
    /// over `RemCycleKind`, mirroring Swift `DreamingDaemon.runCycleForKind`
    /// (DreamingDaemon.swift:1568). The arms are fixed:
    ///
    /// - `Alpha` -> `pump(now, session_id, ..)`. `session_id` brackets the
    ///   cycle's `dream_cycle_will_start` / `dream_cycle_did_end` hooks.
    /// - `Theta` -> `run_theta_cycle(now, reader, sink)`.
    /// - `Beta` -> `run_beta_cycle(now)` (the plain variant, no HNSW seam).
    /// - `Omega` -> `run_omega_cycle(now, reader, sink)`.
    ///
    /// `session_id` is consumed only by the Alpha arm; Theta, Beta and Omega
    /// ignore it, as in Swift. `reward_source` is likewise consumed only by
    /// Alpha. Returns the cycle report when the cycle ran (`None` for an Alpha
    /// gate that did not fire, a Theta window with fewer than two used
    /// drawers, or an Omega pass with nothing to retire).
    ///
    /// Theta, Beta and Omega are not due-checked here: callers gate those on
    /// `theta_due`, `beta_due` or `omega_due`. Alpha goes through `pump`, which
    /// applies its own gates (inactive in `Event` mode, and `tick_interval_ms`
    /// since the last timer fire); `timer_due` mirrors them for callers that
    /// want to skip the call. The resident governor and
    /// the dream runner currently drive each cycle through their own gated
    /// paths, so this dispatcher has no production caller (Swift's
    /// `runCycleForKind` has none either); it is covered by
    /// `tests/run_cycle_for_kind_tests.rs`.
    ///
    /// DETERMINISM: `now_epoch_secs` is injected by the caller; no clock read.
    pub fn run_cycle_for_kind<R, Q, S>(
        &mut self,
        kind: RemCycleKind,
        now_epoch_secs: f64,
        session_id: &str,
        reader: &R,
        reward_source: &Q,
        sink: &mut S,
    ) -> Option<DreamingCycleReport>
    where
        R: DreamingSubstrateReader,
        Q: RewardSource,
        S: DreamingProposalSink,
    {
        match kind {
            RemCycleKind::Alpha => {
                self.pump(now_epoch_secs, session_id, reader, reward_source, sink)
            }
            RemCycleKind::Theta => self.run_theta_cycle(now_epoch_secs, reader, sink),
            RemCycleKind::Beta => self.run_beta_cycle(now_epoch_secs),
            RemCycleKind::Omega => self.run_omega_cycle(now_epoch_secs, reader, sink),
        }
    }

    /// Cheap predicate: would the timer path of `pump(now)` fire at `now`?
    ///
    /// Lets the resident governor SKIP building the (expensive) substrate-reader
    /// snapshot on ticks where the timer interval has not elapsed. Without this,
    /// the governor builds an EstateDreamingReader — a full `recall_trace` window
    /// scan and dreaming-queue probe — on every base tick (sub-second), even though
    /// dreaming fires only every `tick_interval_ms` (300 s default); on a high-traffic
    /// estate that contends the estate connection with the encode drain. Mirrors the
    /// gate inside `pump`; does NOT mutate state. `.event` mode never fires on the
    /// timer path, so it returns false (the governor drives the timer path only).
    pub fn timer_due(&self, now_epoch_secs: f64) -> bool {
        if self.trigger_mode == DreamingTriggerMode::Event {
            return false;
        }
        let interval_secs = self.policy.tick_interval_ms as f64 / 1000.0;
        match self.last_timer_fire_epoch_secs {
            None => true,
            Some(last) => (now_epoch_secs - last) >= interval_secs,
        }
    }

    // ─── REM dispatch table — cadence constants ─────────────────

    /// Maximum used-drawer set size for THETA pair enumeration.
    ///
    /// An uncapped N-drawer set produces N×(N-1)/2 pairs, which is O(N²) in
    /// memory and CPU. At 200 the worst case is 19 900 pairs — comparable to a
    /// busy ALPHA cycle and well within memory budget. Drawers beyond the cap
    /// are sorted away deterministically (BTreeSet iteration order = sorted →
    /// first 200 lexicographically).
    pub const THETA_USED_DRAWER_CAP: usize = 200;

    /// THETA cadence: 24 h in seconds (daily default).
    pub const THETA_CADENCE_SECS: f64 = 86_400.0;

    /// BETA cadence: 7 days in seconds (weekly default).
    pub const BETA_CADENCE_SECS: f64 = 604_800.0;

    /// OMEGA cadence: 14 days in seconds (biweekly default).
    pub const OMEGA_CADENCE_SECS: f64 = 1_209_600.0;

    // ─── REM dispatch table — due-checks ────────────────

    /// True iff the REM-THETA daily-consolidation cycle is due at `now_epoch_secs`.
    ///
    /// Due when the elapsed time since the last run is ≥ 24 h, OR when THETA has
    /// never run (None → overdue on first invocation — the correct cold-start
    /// behaviour; a fresh estate with recall_trace data should consolidate
    /// immediately).
    pub fn theta_due(&self, now_epoch_secs: f64) -> bool {
        match self.last_theta_run_epoch_secs {
            None => true,
            Some(last) => (now_epoch_secs - last) >= Self::THETA_CADENCE_SECS,
        }
    }

    /// True iff the REM-BETA weekly-prune cycle is due at `now_epoch_secs`.
    ///
    /// Due when `now >= last_beta_run + 7 d`, or when BETA has never run
    /// (None → overdue on first invocation).
    pub fn beta_due(&self, now_epoch_secs: f64) -> bool {
        match self.last_beta_run_epoch_secs {
            None => true,
            Some(last) => (now_epoch_secs - last) >= Self::BETA_CADENCE_SECS,
        }
    }

    /// True iff the REM-OMEGA biweekly-retire cycle is due at `now_epoch_secs`.
    ///
    /// Due when `now >= last_omega_run + 14 d`, or when OMEGA has never run
    /// (None → overdue on first invocation).
    pub fn omega_due(&self, now_epoch_secs: f64) -> bool {
        match self.last_omega_run_epoch_secs {
            None => true,
            Some(last) => (now_epoch_secs - last) >= Self::OMEGA_CADENCE_SECS,
        }
    }

    // ─── REM-THETA cycle ─────────────────────────────────

    /// Daily bounded consolidation sweep (NEURONKIT_SPEC § 12.6 THETA row).
    ///
    /// Window: the last 24 h of `recall_trace`, bounded by the recalled set²
    /// (never estate shape). The cycle reads all recall_trace rows in the window,
    /// forms pairs from `used=true` drawers only, bumps `co_recall_counts`,
    /// calls `dreaming_decision::decide` (§ 12.5 math UNCHANGED), emits proposals,
    /// updates `consolidated`, writes one diary entry, and advances
    /// `last_theta_run_epoch_secs`. Returns `None` when there are fewer than two
    /// used drawers in the window (nothing to consolidate).
    ///
    /// `reader` must be constructed with the THETA 24 h window (since = now − 86400s).
    /// The dream_runner passes a fresh reader built for the THETA window; the
    /// governor's tick path does the same. Callers gate on `theta_due` first.
    ///
    /// DETERMINISM: `now_epoch_secs` is injected; no `SystemTime::now()` inside.
    pub fn run_theta_cycle<R, S>(
        &mut self,
        now_epoch_secs: f64,
        reader: &R,
        sink: &mut S,
    ) -> Option<DreamingCycleReport>
    where
        R: DreamingSubstrateReader,
        S: DreamingProposalSink,
    {
        pair_last_seen::stamp_unseen_pairs(
            &mut self.last_co_recalled_epoch_secs,
            &self.consolidated,
            &self.co_recall_counts,
            now_epoch_secs,
        );

        // Step 1: read the 24 h recall_trace window (reader is pre-constructed
        // with the correct window by the caller).
        let traces = reader.recent_recall_traces();

        // Step 2: build reward by target (used → 1.0, unused → 0.0).
        // Keep the strongest signal per target across the full window.
        let mut reward_by_target: BTreeMap<String, f32> = BTreeMap::new();
        for trace in &traces {
            let r: f32 = if trace.used { 1.0 } else { 0.0 };
            let cur = reward_by_target.get(&trace.target).copied().unwrap_or(0.0);
            reward_by_target.insert(trace.target.clone(), cur.max(r));
        }

        // Collect the used-drawer set: only drawers with a `used` trace in the
        // window are eligible for co-recall pairing. Sorted for determinism.
        // Cap at THETA_USED_DRAWER_CAP to bound pair-enumeration cost: an
        // uncapped N-drawer set produces N×(N-1)/2 pairs. At the cap of 200
        // the worst case is 19 900 pairs — comparable to a busy ALPHA cycle
        // and well within memory budget. Drawers beyond the cap are sorted
        // away deterministically (sorted → first 200 lexicographically).
        let full_used_set: Vec<String> = traces
            .iter()
            .filter(|t| t.used)
            .map(|t| t.target.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let used_set: Vec<String> = full_used_set
            .into_iter()
            .take(Self::THETA_USED_DRAWER_CAP)
            .collect();

        // Nothing to consolidate if fewer than 2 used drawers in the window.
        if used_set.len() < 2 {
            // Advance last-run timestamp even on a no-op so the next cadence gate
            // measures from this run (avoids a burst of empty theta cycles on a
            // low-recall estate).
            self.last_theta_run_epoch_secs = Some(now_epoch_secs);
            return None;
        }

        // Steps 3 & 4: enumerate all distinct co-recall pairs over the used set,
        // bump co_recall_counts once per pair. THETA bumps represent the day's
        // cross-event co-recall accumulation (the 24 h window is one logical event).
        let mut distinct_pairs: Vec<(String, String)> = Vec::new();
        let mut seen_pair_keys: BTreeSet<String> = BTreeSet::new();
        for i in 0..used_set.len() {
            for j in (i + 1)..used_set.len() {
                let a = &used_set[i];
                let b = &used_set[j];
                self.bump_co_recall(a, b, now_epoch_secs);
                let key = candidate_key(a, b);
                if seen_pair_keys.insert(key) {
                    distinct_pairs.push((a.clone(), b.clone()));
                }
            }
        }

        // Build the Observation list. `attempts` is read AFTER bumping so the count
        // reflects the cumulative co-recall history including the bump THETA just applied.
        let observations: Vec<dreaming_decision::Observation> = distinct_pairs
            .iter()
            .map(|(a, b)| dreaming_decision::Observation {
                endpoint_a: a.clone(),
                endpoint_b: b.clone(),
                attempts: self.co_recall_count(a, b) as i64,
                evidence_targets: vec![a.clone(), b.clone()],
            })
            .collect();

        // Step 5 (prep): the pairs REM-THETA suppresses, an active dreamed or
        // active declared tunnel. A retired tunnel (dreamed tunnels OMEGA
        // retired included) is in neither set: its key here would block a new
        // proposal for its pair forever, even when evidence warrants the
        // association again. A proposed key whose pair now has one of these
        // tunnels is settled and dropped from `proposed_keys`, so the pair can
        // be proposed again once its tunnel is gone.
        let existing_tunnel_keys = theta_suppressed_keys(reader);
        settle_proposed_keys(&mut self.proposed_keys, &existing_tunnel_keys);

        // Step 5: delegate to decide() (§ 12.5 math UNCHANGED). EWC++ decay is
        // applied by decide() via the `consolidated` map.
        let outcome = dreaming_decision::decide(
            &observations,
            &reward_by_target,
            &existing_tunnel_keys,
            &self.proposed_keys,
            &self.consolidated,
            self.policy.min_confidence,
            self.policy.min_attempts,
            self.policy.min_success_rate,
        );

        // Step 6: fold consolidation + emit proposals ("propose + adjust").
        self.consolidated = outcome.updated_consolidated.clone();
        let mut proposals_emitted: Vec<ProposeFrameOut> = Vec::new();
        for c in &outcome.emitted {
            let frame = ProposeFrameOut {
                target: c.endpoint_a.clone(),
                kind: "miningPattern".to_string(),
                justification: format!(
                    "theta: cross-event consolidation {}<->{} (attempts {}, confidence {})",
                    c.endpoint_a, c.endpoint_b, c.attempts, c.confidence
                ),
            };
            sink.propose(frame.clone());
            self.proposed_keys.insert(c.key.clone());
            proposals_emitted.push(frame);
        }

        // Step 7: one diary entry for this THETA cycle.
        self.cycle_count += 1;
        let entry = DreamingDiaryEntry {
            agent_name: AGENT_NAME.to_string(),
            // keep-in-sync: sensitivity_inheritance_diary_guard_tests.rs mirrors this format
            // string exactly to verify the counts-only invariant (§D.4). If you change this
            // format (add drawer content, IDs, or non-count fields), update the guard test.
            entry: format!(
                "theta cycle {}: window 24h, used-set {}, pairs {}, proposed {}, suppressed {}, below-threshold {}",
                self.cycle_count,
                used_set.len(),
                observations.len(),
                proposals_emitted.len(),
                outcome.suppressed_duplicates,
                outcome.below_threshold,
            ),
            topic: "dreaming-theta".to_string(),
            wing: DIARY_WING.to_string(),
            room: "diary".to_string(),
        };
        sink.record_cycle_diary(entry.clone());

        self.last_theta_run_epoch_secs = Some(now_epoch_secs);

        Some(DreamingCycleReport {
            candidates_considered: observations.len(),
            proposals_emitted,
            dreamed_tunnel_pairs: Vec::new(),
            suppressed_duplicates: outcome.suppressed_duplicates,
            below_threshold: outcome.below_threshold,
            candidate_scores: outcome.scores,
            reward_by_target,
            diary_entry: entry,
        })
    }

    // ─── THETA-gate basis-retrain helper ─────────────────────────────────────

    /// Run a THETA cycle and fire the daily basis-retrain hook (if provided).
    ///
    /// Wraps `run_theta_cycle` and calls `hook.retrain(now_epoch_secs)` once
    /// per invocation — including on the early-return no-data path — so the
    /// embedding basis stays current on a daily cadence regardless of whether
    /// THETA had anything to consolidate.
    ///
    /// Degraded and error outcomes emit their respective metrics once and
    /// leave the cycle result unchanged.
    ///
    /// DETERMINISM: `now_epoch_secs` is passed to the hook — the hook must
    /// not read the system clock internally.
    ///
    /// Pass `hook: None` to skip the daily retrain (equivalent to calling
    /// `run_theta_cycle` directly).
    ///
    /// Test-only seam in production terms: the shipped runtime path is the
    /// AutonomicGovernor firing the retrain INLINE after `run_theta_cycle`
    /// returns, after releasing its coordinator lock. This wrapper exists
    /// so the gate/hook contract is testable without a governor. Injecting the hook
    /// into the daemon is an intentional architectural asymmetry, documented in
    /// NEURONKIT_SPEC §12.6.1.
    pub fn run_theta_cycle_with_hook<R, S, H>(
        &mut self,
        now_epoch_secs: f64,
        reader: &R,
        sink: &mut S,
        hook: Option<&mut H>,
    ) -> Option<DreamingCycleReport>
    where
        R: DreamingSubstrateReader,
        S: DreamingProposalSink,
        H: ThetaBasisRetrainHook,
    {
        let result = self.run_theta_cycle(now_epoch_secs, reader, sink);

        // Fire daily basis-retrain hook once per THETA gate invocation,
        // including on the early-return no-data path (result == None). A stale
        // basis degrades dense recall regardless of whether THETA consolidated.
        if let Some(h) = hook {
            // `Ok(false)` reports degraded; `Err` reports the error metric.
            // Both leave the cycle result unchanged (non-fatal).
            self.report_theta_outcome(h.retrain(now_epoch_secs), now_epoch_secs);
        }

        result
    }

    // ─── REM-BETA cycle ──────────────────────────────────

    /// Confidence floor below which a `consolidated` entry is pruned by
    /// REM-BETA. An entry strictly below this value has decayed to the point
    /// where even repeated `EWC_RETENTION` (0.9) applications can never
    /// drive it above any reasonable `min_confidence` gate (default 0.7).
    /// At 0.01 × 0.9 = 0.009 — orders of magnitude below any gate value.
    ///
    /// Chosen as an absolute constant (not policy-derived) so BETA's GC
    /// boundary is stable across policy changes.
    pub const BETA_PRUNE_FLOOR: f32 = 0.01;

    /// REM-BETA (weekly prune/GC) — recall-driven dreaming
    ///
    /// Memory-only GC that keeps the in-memory dreaming stores bounded by
    /// recall activity. Mutates only `consolidated`, `co_recall_counts` and the
    /// per-pair last co-recall times, then the caller snapshot-persists the
    /// shrunken state via its policy store. Makes no tunnel writes and does not
    /// touch recall_trace, the dreaming queue, or any estate row — the
    /// "Tunnel writes: none" column of the § 12.6 BETA row is enforced
    /// structurally: the function takes no sink, so it cannot emit proposals,
    /// diary entries, or tunnel prunes.
    ///
    /// ## Prune rules, in order
    ///
    /// 1. **Stamp:** every key of `consolidated` or `co_recall_counts` with no
    ///    last co-recall time gets `now_epoch_secs`, so a pair restored from a
    ///    state saved without times is kept for one full window from here.
    /// 2. **Age prune (S-623):** drop a key from `consolidated`,
    ///    `co_recall_counts` and the time map when
    ///    `now − last co-recall > policy.beta_prune_window_secs` (strictly),
    ///    unless its confidence is at least `policy.min_confidence` AND its
    ///    count at least `policy.min_attempts`. A key missing from one map
    ///    fails that map's condition.
    /// 3. **Floor:** drop `consolidated` keys whose confidence <
    ///    `BETA_PRUNE_FLOOR` (0.01). At that level the entry can never
    ///    meaningfully influence a future `decide()` outcome via EWC++ without
    ///    fresh raw evidence — 0.01 × 0.9 = 0.009. Fresh raw evidence will
    ///    re-insert the pair at full strength.
    /// 4. **Orphans:** drop `co_recall_counts` keys absent from `consolidated`.
    ///    An orphaned count holds memory of recall activity the EWC store no
    ///    longer supports; keeping it would let `min_attempts` gate on stale
    ///    evidence with no confidence anchoring it.
    /// 5. **Cut times:** drop every time whose key is in neither map.
    ///
    /// Then `last_beta_run_epoch_secs` becomes `now_epoch_secs`.
    ///
    /// The caller persists daemon state after calling this method by passing
    /// `daemon.daemon_state()` to `policy_store.save_daemon_state()`. The daemon
    /// does not own the policy store; the caller does the save, consistent with the
    /// THETA pattern.
    ///
    /// Returns `None` — BETA produces no proposals and writes no diary entry.
    ///
    /// DETERMINISM: `now_epoch_secs` is injected; no `SystemTime::now()` inside.
    pub fn run_beta_cycle(&mut self, now_epoch_secs: f64) -> Option<DreamingCycleReport> {
        pair_last_seen::stamp_unseen_pairs(
            &mut self.last_co_recalled_epoch_secs,
            &self.consolidated,
            &self.co_recall_counts,
            now_epoch_secs,
        );

        let aged = pair_last_seen::keys_to_prune(
            &self.consolidated,
            &self.co_recall_counts,
            &self.last_co_recalled_epoch_secs,
            now_epoch_secs,
            self.policy.beta_prune_window_secs,
            self.policy.min_confidence,
            self.policy.min_attempts,
        );
        for key in &aged {
            self.consolidated.remove(key);
            self.co_recall_counts.remove(key);
            self.last_co_recalled_epoch_secs.remove(key);
        }

        let below_floor: Vec<String> = self
            .consolidated
            .iter()
            .filter(|(_, v)| **v < Self::BETA_PRUNE_FLOOR)
            .map(|(k, _)| k.clone())
            .collect();
        for key in &below_floor {
            self.consolidated.remove(key);
        }
        let consolidated = &self.consolidated;
        self.co_recall_counts.retain(|k, _| consolidated.contains_key(k));
        let counts = &self.co_recall_counts;
        self.last_co_recalled_epoch_secs
            .retain(|k, _| consolidated.contains_key(k) || counts.contains_key(k));

        self.last_beta_run_epoch_secs = Some(now_epoch_secs);
        None
    }

    // ─── REM-OMEGA cycle ───────────────────────────────

    /// REM-OMEGA (biweekly retire) — recall-driven dreaming
    ///
    /// Retires dreamed tunnels that have not been reinforced by co-recall
    /// within the 14-day OMEGA window. The retire predicate is:
    ///
    ///   `isDreamed AND NOT reinforced`
    ///
    /// where "reinforced" means BOTH tunnel endpoints (`source_drawer_id`,
    /// `target_drawer_id`) appear in any recall-trace row in the
    /// `[now − OMEGA_CADENCE_SECS, now]` window (used OR unused traces count —
    /// presence in context signals the link is still active).
    ///
    /// §12.8 guard: declared tunnels (`is_dreamed() == false`) are never retired.
    /// `reader.dreamed_active_tunnels()` enforces this at the source — it returns
    /// only tunnels where `is_dreamed() == true` — so the body never sees declared
    /// tunnels.
    ///
    /// Retirement is reversible. For a candidate passing the §12.5 gate whose
    /// pair has a retired dreamed tunnel, the GeniusLocusKit R-284 dream sink
    /// (both ports; Rust `write_dreamed_tunnels`) revives it under the same id,
    /// clearing retired bit 13 through LocusKit's `unretire_tunnel_audited`,
    /// with no new row and no `associate` step. A declared tunnel is never
    /// touched. REM-ALPHA (`run_cycle`) routes each passing candidate to that
    /// sink through `DreamingProposalSink::write_dreamed_tunnels`, which
    /// revives a retired dreamed pair.
    /// The retired tunnel remains in `all_tunnels()` for full audit history.
    ///
    /// After retirement the recall-trace table is pruned of rows older than the
    /// window start (`now − OMEGA_CADENCE_SECS`) to keep the table bounded —
    /// mirroring the pattern ALPHA applies after its reward sweep.
    ///
    /// The caller (autonomic_governor) passes a reader built for the OMEGA window
    /// and a fresh EstateDreamingSink — the same pattern as THETA.
    ///
    /// DETERMINISM: `now_epoch_secs` is injected; no `SystemTime::now()` inside.
    pub fn run_omega_cycle<R, S>(
        &mut self,
        now_epoch_secs: f64,
        reader: &R,
        sink: &mut S,
    ) -> Option<DreamingCycleReport>
    where
        R: DreamingSubstrateReader,
        S: DreamingProposalSink,
    {
        // ── Step 1: fetch dreamed active tunnels (§12.8 guard baked in) ──────
        // `dreamed_active_tunnels()` returns only tunnels where
        // `is_dreamed() == true` AND `is_retired() == false`. Declared tunnels
        // are excluded at the source — the body never even sees them.
        let candidates = reader.dreamed_active_tunnels();

        // No dreamed-active tunnels → advance cadence and exit.
        // Common case on LocusOnly or newly-seeded estates.
        if candidates.is_empty() {
            self.last_omega_run_epoch_secs = Some(now_epoch_secs);
            return None;
        }

        // ── Step 2: build the reinforcement set from the OMEGA window ────────
        // Both `used` and `unused` traces count for reinforcement: presence in
        // any recall during the window signals the context is still active.
        // Reinforcement does not require a reward; it requires presence.
        let traces = reader.recent_recall_traces();
        let reinforced: BTreeSet<String> = traces.into_iter().map(|t| t.target).collect();

        // ── Step 3: classify and retire ──────────────────────────────────────
        // For each dreamed-active tunnel, both endpoints must appear in the
        // reinforcement set. If either is absent, retire the tunnel.
        let mut retired_count: usize = 0;
        for tunnel in &candidates {
            if !reinforced.contains(&tunnel.source_drawer_id)
                || !reinforced.contains(&tunnel.target_drawer_id)
            {
                // Retire: flip bit 13. `retire_tunnel` delegates through the
                // DreamingProposalSink seam → GLK → Estate → DrawerStore (B-1).
                // The "dreaming-daemon" changedBy tag lets audit logs distinguish
                // OMEGA retirements from manual ones.
                sink.retire_tunnel(&tunnel.id, AGENT_NAME, now_epoch_secs as i64);
                retired_count += 1;
            }
        }

        sink.prune_recall_traces(&recall_window_bound(
            (now_epoch_secs - Self::OMEGA_CADENCE_SECS).max(0.0),
        ));

        // ── Step 5: write diary entry ─────────────────────────────────────────
        self.cycle_count += 1;
        let reinforced_count = candidates.len() - retired_count;
        let entry = DreamingDiaryEntry {
            agent_name: AGENT_NAME.to_string(),
            // keep-in-sync: sensitivity_inheritance_diary_guard_tests.rs mirrors this format
            // string exactly to verify the counts-only invariant (§D.4). If you change this
            // format (add drawer content, IDs, or non-count fields), update the guard test.
            entry: format!(
                "omega cycle {}: window 14d, dreamed-active {}, reinforced {}, retired {}",
                self.cycle_count,
                candidates.len(),
                reinforced_count,
                retired_count,
            ),
            topic: "dreaming-omega".to_string(),
            wing: DIARY_WING.to_string(),
            room: "diary".to_string(),
        };
        sink.record_cycle_diary(entry.clone());

        // ── Step 6: advance last-run timestamp ───────────────────────────────
        // The caller (autonomic_governor) persists daemon_state() after this
        // returns, snapshotting the updated last_omega_run_epoch_secs for
        // cross-restart persistence.
        self.last_omega_run_epoch_secs = Some(now_epoch_secs);

        // ── Step 7: build report ──────────────────────────────────────────────
        // OMEGA has no candidates-considered / proposals-emitted / scores in
        // the ALPHA/THETA sense. Map retire counts onto the report fields:
        //   candidates_considered = dreamed-active tunnels evaluated
        //   proposals_emitted     = [] (OMEGA emits no proposals; see §12.6)
        //   dreamed_tunnel_pairs  = [] (OMEGA writes no dreamed tunnels)
        //   suppressed_duplicates = reinforced tunnels (kept, not retired)
        //   below_threshold       = 0 (no threshold gate in OMEGA)
        //   candidate_scores      = {} (no scoring in OMEGA)
        //   reward_by_target      = {} (OMEGA does not use the reward model)
        Some(DreamingCycleReport {
            candidates_considered: candidates.len(),
            proposals_emitted: Vec::new(),
            dreamed_tunnel_pairs: Vec::new(),
            suppressed_duplicates: reinforced_count,
            below_threshold: 0,
            candidate_scores: BTreeMap::new(),
            reward_by_target: BTreeMap::new(),
            diary_entry: entry,
        })
    }

    // ─── Test helper ─────────────────────────────────────────────────────────────

    /// Return the last-run epoch-seconds for the given REM cycle kind. Used by
    /// tests to assert cadence gate state without reading daemon_state().
    pub fn last_run_epoch_secs(&self, kind: &str) -> Option<f64> {
        match kind {
            "theta" => self.last_theta_run_epoch_secs,
            "beta" => self.last_beta_run_epoch_secs,
            "omega" => self.last_omega_run_epoch_secs,
            _ => None,
        }
    }

    /// Event-gated pump — the event-path entry point for the resident loop.
    /// `session_id` is caller-owned and passed unchanged to both audit markers.
    ///
    /// - **`.event`** and **`.hybrid`**: fires when `observation_count` meets
    ///   `policy.event_observation_threshold`. Does NOT update
    ///   `last_timer_fire_epoch_secs` — timer and event paths are independent
    ///   in `.hybrid` mode.
    /// - **`.timer`**: returns `None` unconditionally — the event path is
    ///   inactive for timer mode.
    ///
    /// The caller derives `observation_count` from the estate's pending
    /// dreaming-queue job count; this keeps the seam contract intact (the
    /// daemon drains the queue inside `run_cycle` via
    /// `DreamingSubstrateReader::drain_dreaming_window()`).
    pub fn pump_on_event<R, Q, S>(
        &mut self,
        observation_count: i64,
        now_epoch_secs: f64,
        session_id: &str,
        reader: &R,
        reward_source: &Q,
        sink: &mut S,
    ) -> Option<DreamingCycleReport>
    where
        R: DreamingSubstrateReader,
        Q: RewardSource,
        S: DreamingProposalSink,
    {
        // `.timer` mode: event path is inactive.
        if self.trigger_mode == DreamingTriggerMode::Timer {
            return None;
        }

        // Gate: the estate must have enough activity to warrant dreaming.
        if observation_count < self.policy.event_observation_threshold {
            return None;
        }

        // Event fires do NOT update `last_timer_fire_epoch_secs` — the timer
        // countdown is independent of the event path.
        Some(self.run_cycle(now_epoch_secs, session_id, reader, reward_source, sink))
    }

    /// Run one dreaming cycle (steps 1-7) against the seams, bracketing it
    /// under the caller-owned `session_id` without transforming it.
    ///
    /// DETERMINISM: `now_epoch_secs` is the injected timestamp the caller
    /// supplies for all cycle-start and cycle-complete telemetry events. No
    /// `SystemTime::now()` call exists in the cycle path — the caller (the
    /// resident pump loop via `pump`, or a test harness) owns the clock.
    /// This is the conformance contract: cycle timestamps never come from the wall clock.
    pub fn run_cycle<R, Q, S>(
        &mut self,
        now_epoch_secs: f64,
        session_id: &str,
        reader: &R,
        reward_source: &Q,
        sink: &mut S,
    ) -> DreamingCycleReport
    where
        R: DreamingSubstrateReader,
        Q: RewardSource,
        S: DreamingProposalSink,
    {
        // Self-report: cycle-start event. Off-path cost is a single
        // AtomicBool::load + branch (~1 ns) (NEURONKIT_REPORT_001).
        //
        // The start and complete timestamps both use the injected `now_epoch_secs`
        // — the same instant the caller observed. This keeps telemetry
        // deterministic in tests (no wall-clock jitter) and enforces the
        // conformance contract (cycle timestamps are not sourced from SystemTime).
        // Preserve the caller-owned bracket identity verbatim: start before
        // step 1, end after the cycle's last write.
        sink.dream_cycle_will_start(session_id, now_epoch_secs);
        pair_last_seen::stamp_unseen_pairs(
            &mut self.last_co_recalled_epoch_secs,
            &self.consolidated,
            &self.co_recall_counts,
            now_epoch_secs,
        );

        let cycle_start_ts = now_epoch_secs;
        {
            let mut start_tags = std::collections::HashMap::new();
            start_tags.insert("status".to_string(), "start".to_string());
            start_tags.insert("cycle".to_string(), (self.cycle_count + 1).to_string());
            report!(StatSample::metric(
                "neuronkit.dream.cycle".to_string(),
                1.0,
                start_tags,
                cycle_start_ts,
            ));
        }

        // Step 1: reward retrieval. Keep the strongest signal per target.
        let traces = reader.recent_recall_traces();
        let mut reward_by_target: BTreeMap<String, f32> = BTreeMap::new();
        for trace in &traces {
            let r = reward_source.reward(trace);
            let cur = reward_by_target.get(&trace.target).copied().unwrap_or(0.0);
            reward_by_target.insert(trace.target.clone(), cur.max(r));
        }

        sink.prune_recall_traces(&recall_window_bound(
            now_epoch_secs - RECALL_TRACE_RETENTION_DAYS * 86_400.0,
        ));

        // Step 2: drain dreaming-queue windows and build co-recall pairs.
        // Each window is the drawer-ID set from one DreamingItem (one recall
        // event that co-recalled ≥ 2 drawers). We enumerate every distinct
        // unordered pair within each window and bump `co_recall_counts` once
        // per pair per window — counts accumulate across drain events so they
        // reflect total co-recall history, not just this cycle's windows. The
        // drain is non-exclusive; consumed jobs are replied Done inside the
        // adapter before the call returns.
        let windows = reader.drain_dreaming_window();
        let mut distinct_pairs: Vec<(String, String)> = Vec::new();
        let mut seen_pair_keys: BTreeSet<String> = BTreeSet::new();
        for window in &windows {
            if window.len() < 2 {
                continue; // cannot form a pair
            }
            for i in 0..window.len() {
                for j in (i + 1)..window.len() {
                    let a = &window[i];
                    let b = &window[j];
                    // Bump per drain event (once per pair per window).
                    self.bump_co_recall(a, b, now_epoch_secs);
                    // Collect the pair once per cycle for the decide() input.
                    let key = candidate_key(a, b);
                    if seen_pair_keys.insert(key) {
                        // Canonical order: candidate_key puts smaller first.
                        let (first, second) = if a <= b {
                            (a.clone(), b.clone())
                        } else {
                            (b.clone(), a.clone())
                        };
                        distinct_pairs.push((first, second));
                    }
                }
            }
        }
        // Build the Observation list for decide(). `attempts` is read after
        // bumping so it reflects the cumulative co-recall count. `evidence_targets`
        // are [a, b] — the co-recalled drawers are their own evidence.
        let decision_obs: Vec<dreaming_decision::Observation> = distinct_pairs
            .iter()
            .map(|(a, b)| dreaming_decision::Observation {
                endpoint_a: a.clone(),
                endpoint_b: b.clone(),
                // co_recall_count returns u64; cast to i64 for the decide() interface.
                // Counts are non-negative by construction (only incremented).
                attempts: self.co_recall_count(a, b) as i64,
                evidence_targets: vec![a.clone(), b.clone()],
            })
            .collect();
        let candidates_considered = decision_obs.len();

        // Step 5 (prep): the pairs REM-ALPHA suppresses. A live dreamed tunnel
        // means the pair is already linked; a declared tunnel blocks every
        // dreamed write to its pair. A retired dreamed tunnel is in neither
        // set, so gated co-recall sends its pair again for revival.
        let existing_tunnel_keys = alpha_suppressed_keys(reader);
        // ALPHA's duplicate check is those pairs plus decide's this-cycle
        // dedupe, so `already_proposed_keys` is empty. The shared
        // `proposed_keys` holds THETA proposals and is persisted; a key leaves
        // it only when THETA sees an active tunnel for its pair, so reading it
        // here would block creating or reviving a dreamed tunnel for a pair
        // THETA proposed.
        let outcome = dreaming_decision::decide(
            &decision_obs,
            &reward_by_target,
            &existing_tunnel_keys,
            &BTreeSet::new(),
            &self.consolidated,
            self.policy.min_confidence,
            self.policy.min_attempts,
            self.policy.min_success_rate,
        );

        // Fold consolidation back; send every cleared pair to the dream sink in
        // one call. REM-ALPHA files no proposals (R-284 item 1), so the
        // `proposals_emitted` it reports stays empty.
        self.consolidated = outcome.updated_consolidated.clone();
        let proposals_emitted: Vec<ProposeFrameOut> = Vec::new();
        let dreamed_tunnel_pairs: Vec<DreamTunnelPair> = outcome
            .emitted
            .iter()
            .map(|c| DreamTunnelPair {
                source_drawer_id: c.endpoint_a.clone(),
                target_drawer_id: c.endpoint_b.clone(),
            })
            .collect();
        if !dreamed_tunnel_pairs.is_empty() {
            sink.write_dreamed_tunnels(&dreamed_tunnel_pairs, AGENT_NAME, now_epoch_secs);
        }

        // Step 7: exactly one diary entry. The integer summary is
        // byte-stable.
        self.cycle_count += 1;

        // Self-report: cycle-complete event with observation, proposal and
        // dreamed-tunnel counts (NEURONKIT_REPORT_001). The metric value is the
        // proposal count; `dreamed_tunnels` counts the pairs sent to the sink.
        //
        // The complete timestamp reuses `now_epoch_secs` (the injected instant)
        // rather than reading the system clock again. The cycle duration is
        // sub-millisecond in all benchmarked cases; the conformance benefit
        // (determinism, no wall-clock dependency) outweighs the tiny imprecision.
        let cycle_complete_ts = now_epoch_secs;
        {
            let mut complete_tags = std::collections::HashMap::new();
            complete_tags.insert("status".to_string(), "complete".to_string());
            complete_tags.insert("cycle".to_string(), self.cycle_count.to_string());
            complete_tags.insert("drawers_touched".to_string(), candidates_considered.to_string());
            complete_tags.insert("proposals".to_string(), proposals_emitted.len().to_string());
            complete_tags.insert("dreamed_tunnels".to_string(), dreamed_tunnel_pairs.len().to_string());
            report!(StatSample::metric(
                "neuronkit.dream.cycle".to_string(),
                proposals_emitted.len() as f64,
                complete_tags,
                cycle_complete_ts,
            ));
        }

        let entry = DreamingDiaryEntry {
            agent_name: AGENT_NAME.to_string(),
            // keep-in-sync: sensitivity_inheritance_diary_guard_tests.rs mirrors this format
            // string exactly to verify the counts-only invariant (§D.4). If you change this
            // format (add drawer content, IDs, or non-count fields), update the guard test.
            entry: format!(
                "dreaming cycle {}: considered {}, proposed {}, suppressed {}, below-threshold {}",
                self.cycle_count,
                candidates_considered,
                proposals_emitted.len(),
                outcome.suppressed_duplicates,
                outcome.below_threshold
            ),
            topic: "dreaming-cycle".to_string(),
            wing: DIARY_WING.to_string(),
            room: "diary".to_string(),
        };
        sink.record_cycle_diary(entry.clone());

        // ── Bandit reward observation and re-selection ───────────────────────
        // Reward is the mean recall-trace reward this cycle: high when callers
        // acted on the substrate state the trigger mode surfaced (used → 1.0),
        // low when rows went unused (0.0). An empty reward window gets a neutral
        // 0.5 so the arm is neither credited nor penalised. The bandit observes
        // the selected arm's reward and re-selects the trigger mode for the next
        // cycle. Seed is the cycle timestamp's bit pattern — deterministic for the
        // same `now`. The host persists the bandit after the cycle via the policy
        // store's `save_bandit` seam.
        let cycle_reward: f64 = if reward_by_target.is_empty() {
            0.5
        } else {
            let sum: f64 = reward_by_target.values().map(|&r| r as f64).sum();
            sum / reward_by_target.len() as f64
        };
        self.bandit.observe(self.trigger_mode, cycle_reward);
        // Round to the nearest millisecond as i64, then reinterpret the bits as u64.
        let bandit_seed = substrate_types::epoch_millis::epoch_millis_from_secs(now_epoch_secs) as u64;
        self.trigger_mode = self.bandit.select(bandit_seed);

        // Auto-reindex runs after the diary write, in `run_cycle_with_probe` via
        // `check_corpus_growth`, so a reindex error cannot block the diary.

        // End bracket: same session id as the start marker above.
        sink.dream_cycle_did_end(session_id, now_epoch_secs);

        let report = DreamingCycleReport {
            candidates_considered,
            proposals_emitted,
            dreamed_tunnel_pairs,
            suppressed_duplicates: outcome.suppressed_duplicates,
            below_threshold: outcome.below_threshold,
            candidate_scores: outcome.scores,
            reward_by_target,
            diary_entry: entry,
        };
        report
    }

    /// Run one dreaming cycle with an optional corpus growth probe. The probe
    /// is checked after step 7 (diary write) to gate auto-reindex on corpus
    /// growth.
    ///
    /// Pass `probe: None` to skip auto-reindex (equivalent to `run_cycle`).
    /// `session_id` is forwarded unchanged to that cycle's audit markers.
    ///
    /// DETERMINISM: `now_epoch_secs` is passed to `probe.reindex()` — the probe
    /// must not read the system clock internally.
    pub fn run_cycle_with_probe<R, Q, S, P>(
        &mut self,
        now_epoch_secs: f64,
        session_id: &str,
        reader: &R,
        reward_source: &Q,
        sink: &mut S,
        probe: Option<&mut P>,
    ) -> DreamingCycleReport
    where
        R: DreamingSubstrateReader,
        Q: RewardSource,
        S: DreamingProposalSink,
        P: CorpusGrowthProbe,
    {
        let report = self.run_cycle(now_epoch_secs, session_id, reader, reward_source, sink);

        if let Some(p) = probe {
            self.check_corpus_growth(now_epoch_secs, p);
        }

        report
    }

    /// Apply the vocabulary-growth retrain gate after a production host has
    /// completed a cycle and released any coordinator/read locks. Keeping this
    /// as a separate seam lets the resident governor avoid holding the GLK
    /// coordinator mutex across an estate-scale retrain.
    ///
    /// Scoped-basis maintenance runs first and is independent of the drift gate:
    /// a stable total vocabulary must not hide one wing's missing basis. An
    /// incomplete pass is reported as `neuronkit.dream.scoped_basis_degraded`
    /// (twin of Swift `maintainScopedBasis`). The gate itself is
    /// `run_growth_gate`, which reports `auto_reindex` and
    /// `auto_reindex_degraded`.
    pub fn check_corpus_growth<P: CorpusGrowthProbe>(
        &mut self,
        now_epoch_secs: f64,
        probe: &mut P,
    ) {
        match probe.maintain_scoped_basis(now_epoch_secs) {
            Ok(true) => {},
            Ok(false) => self.report_scoped_basis_degraded(now_epoch_secs),
            Err(error) => self.report_dream_error("scoped_basis", &error, now_epoch_secs),
        }
        self.run_growth_gate(now_epoch_secs, probe);
    }

    /// The vocabulary-drift trigger: `max(absolute floor, ceil(fraction ×
    /// baseline))`. The floor dominates at small vocabularies (no thrashing);
    /// the fraction dominates at large ones (proportional drift tolerance).
    /// Shared by the ALPHA gate, the THETA gate and the THETA skip report so the
    /// three can never disagree about what "enough growth" means.
    fn growth_trigger(&self) -> i64 {
        let fractional =
            (self.last_reindex_vocab as f64 * self.reindex_vocab_growth_fraction).ceil() as i64;
        self.reindex_vocab_growth_floor.max(fractional)
    }

    /// The ALPHA vocabulary-growth gate: establish the baseline on the first
    /// call, otherwise retrain when the drift reaches `growth_trigger`.
    ///
    /// Reports `neuronkit.dream.auto_reindex` (value = the delta; tags `cycle`,
    /// `live_vocab`, `since_last_reindex`, `trigger`) before the retrain runs,
    /// and `neuronkit.dream.auto_reindex_degraded` (value = the delta; tags
    /// `cycle`, `live_vocab`) when `probe.reindex` returns `Ok(false)` (a degraded
    /// retrain, or no retrain job claimed here). That result
    /// leaves the baseline where it was, so the next call fires again.
    /// A vocabulary read or reindex error reports `auto_reindex_error` once
    /// and leaves the baseline unchanged.
    fn run_growth_gate<P: CorpusGrowthProbe>(&mut self, now_epoch_secs: f64, probe: &mut P) {
        let live_vocab = match probe.vocab_anchor() {
            Ok(vocab) => vocab,
            Err(error) => {
                self.report_dream_error("auto_reindex", &error, now_epoch_secs);
                return;
            }
        };
        if self.last_reindex_vocab == -1 {
            // First cycle: establish baseline, do not retrain.
            self.last_reindex_vocab = live_vocab;
            return;
        }
        let trigger = self.growth_trigger();
        let delta = live_vocab - self.last_reindex_vocab;
        if delta < trigger {
            return;
        }
        let mut tags = std::collections::HashMap::new();
        tags.insert("cycle".to_string(), self.cycle_count.to_string());
        tags.insert("live_vocab".to_string(), live_vocab.to_string());
        tags.insert("since_last_reindex".to_string(), delta.to_string());
        tags.insert("trigger".to_string(), trigger.to_string());
        report!(StatSample::metric(
            "neuronkit.dream.auto_reindex".to_string(),
            delta as f64,
            tags,
            now_epoch_secs,
        ));
        match probe.reindex(now_epoch_secs) {
            Ok(true) => self.last_reindex_vocab = live_vocab,
            Err(error) => self.report_dream_error("auto_reindex", &error, now_epoch_secs),
            Ok(false) => {
            let mut tags = std::collections::HashMap::new();
            tags.insert("cycle".to_string(), self.cycle_count.to_string());
            tags.insert("live_vocab".to_string(), live_vocab.to_string());
            report!(StatSample::metric(
                "neuronkit.dream.auto_reindex_degraded".to_string(),
                delta as f64,
                tags,
                now_epoch_secs,
            ));
            }
        }
    }

    /// Reports one failed maintenance operation, with Swift's error metric shape.
    pub(crate) fn report_dream_error(&self, operation: &str, error: &dyn std::fmt::Display, now_epoch_secs: f64) {
        let mut tags = std::collections::HashMap::new();
        tags.insert("cycle".to_string(), self.cycle_count.to_string());
        tags.insert("error".to_string(), error.to_string());
        report!(StatSample::metric(format!("neuronkit.dream.{operation}_error"), 1.0, tags, now_epoch_secs));
    }

    /// Reports a hook outcome without collapsing errors into degraded results.
    fn report_theta_outcome(&self, outcome: Result<bool, DreamingError>, now_epoch_secs: f64) {
        match outcome {
            Ok(completed) => self.report_theta_retrain(completed, now_epoch_secs),
            Err(error) => self.report_dream_error("theta_retrain", &error, now_epoch_secs),
        }
    }

    /// Reports `neuronkit.dream.scoped_basis_degraded` (value 1.0, tag `cycle`):
    /// scoped-basis maintenance ran and did not complete, so its debt is
    /// retained for the next pass. Crate-visible so the resident governor, which
    /// runs the THETA scoped-basis pass itself, reports through the same producer.
    pub(crate) fn report_scoped_basis_degraded(&self, now_epoch_secs: f64) {
        let mut tags = std::collections::HashMap::new();
        tags.insert("cycle".to_string(), self.cycle_count.to_string());
        report!(StatSample::metric(
            "neuronkit.dream.scoped_basis_degraded".to_string(),
            1.0,
            tags,
            now_epoch_secs,
        ));
    }

    /// Reports the outcome of a THETA basis retrain: `neuronkit.dream.theta_retrain`
    /// with tag `status=ok` when `completed`, otherwise
    /// `neuronkit.dream.theta_retrain_degraded` with `status=degraded` (a backstop
    /// was reached and the serving basis was kept). Value 1.0, tag `cycle` as well.
    /// Crate-visible so the governor's inline retrain reports
    /// through the same producer as the `run_theta_cycle_with_hook*` seam.
    pub(crate) fn report_theta_retrain(&self, completed: bool, now_epoch_secs: f64) {
        let mut tags = std::collections::HashMap::new();
        tags.insert(
            "status".to_string(),
            if completed { "ok" } else { "degraded" }.to_string(),
        );
        tags.insert("cycle".to_string(), self.cycle_count.to_string());
        let name = if completed {
            "neuronkit.dream.theta_retrain"
        } else {
            "neuronkit.dream.theta_retrain_degraded"
        };
        report!(StatSample::metric(name.to_string(), 1.0, tags, now_epoch_secs));
    }

    /// Reports `neuronkit.dream.theta_retrain_skipped`: the THETA drift gate
    /// found the vocabulary below the trigger, so ALPHA is keeping the basis
    /// current and THETA defers. Value = the delta; tags `cycle`, `live_vocab`,
    /// `delta`, `trigger`. Call it when `theta_retrain_warranted(live_vocab)`
    /// returned `false`; the baseline is established (not -1) in that case, so
    /// the delta is meaningful.
    pub(crate) fn report_theta_retrain_skipped(&self, live_vocab: i64, now_epoch_secs: f64) {
        let delta = live_vocab - self.last_reindex_vocab;
        let mut tags = std::collections::HashMap::new();
        tags.insert("cycle".to_string(), self.cycle_count.to_string());
        tags.insert("live_vocab".to_string(), live_vocab.to_string());
        tags.insert("delta".to_string(), delta.to_string());
        tags.insert("trigger".to_string(), self.growth_trigger().to_string());
        report!(StatSample::metric(
            "neuronkit.dream.theta_retrain_skipped".to_string(),
            delta as f64,
            tags,
            now_epoch_secs,
        ));
    }

    /// Reports a HNSW maintenance outcome: `neuronkit.dream.<operation>` with
    /// value 1.0 and tags `status=ok`, `cycle` when it succeeded, otherwise
    /// `neuronkit.dream.<operation>_error` with value 1.0 and tags `cycle`,
    /// `error`. `HNSWGraphMaintenance` methods return `bool`; a Swift throw maps
    /// to a Rust `false`, so `error` carries a fixed description naming the
    /// operation rather than a thrown error's text.
    fn report_hnsw_outcome(&self, operation: &str, succeeded: bool, now_epoch_secs: f64) {
        let mut tags = std::collections::HashMap::new();
        tags.insert("cycle".to_string(), self.cycle_count.to_string());
        let name = if succeeded {
            tags.insert("status".to_string(), "ok".to_string());
            format!("neuronkit.dream.{operation}")
        } else {
            tags.insert("error".to_string(), format!("{operation} returned false"));
            format!("neuronkit.dream.{operation}_error")
        };
        report!(StatSample::metric(name, 1.0, tags, now_epoch_secs));
    }

    /// Returns true when the THETA daily basis-retrain gate warrants a retrain:
    ///   - First cycle (`last_reindex_vocab == -1` sentinel): always fire —
    ///     THETA acts as a backstop for a dormant ALPHA path on a fresh estate.
    ///   - Subsequent cycles: fire only when vocabulary has grown by at least
    ///     `max(reindex_vocab_growth_floor, ceil(fraction × baseline))` terms
    ///     since the last retrain (same gate as `check_corpus_growth`).
    ///
    /// When returning `true`, the caller MUST retrain and then call
    /// `advance_reindex_vocab(live_vocab)` on success, so a failed retrain
    /// re-fires on the next THETA cycle. Keeping the check and advancement
    /// separate lets the caller skip advancement on error.
    ///
    /// When returning `false` the caller reports the deferral through
    /// `report_theta_retrain_skipped`. The check itself is pure and reports
    /// nothing, so a caller that only asks does not emit a metric.
    pub fn theta_retrain_warranted(&self, live_vocab: i64) -> bool {
        if self.last_reindex_vocab == -1 {
            // First-ever retrain: always fire (establish baseline + retrain
            // in one shot, since ALPHA may not have run yet).
            return true;
        }
        live_vocab - self.last_reindex_vocab >= self.growth_trigger()
    }

    /// Advance the vocabulary baseline to `live_vocab` after a successful retrain.
    ///
    /// Call after both ALPHA and THETA successful retrains so both gates share
    /// the same baseline. A shared baseline prevents double-retrain: an ALPHA
    /// retrain advances the counter, so the next THETA cycle sees no drift.
    pub fn advance_reindex_vocab(&mut self, live_vocab: i64) {
        self.last_reindex_vocab = live_vocab;
    }

    // ─── HNSW maintenance seam ───────────────────────────────────────────────
    //
    // Two `_with_hnsw` variants extend the ALPHA and BETA cycle drivers; only
    // BETA calls HNSWGraphMaintenance operations (compact, reclaim) after its
    // primary dreaming work. The base methods skip HNSW maintenance.
    //
    // THETA has no `_with_hnsw` variant and calls nothing on this seam. The
    // THETA retrain publishes through CorpusKit's
    // `publish_shadow_registry_into`; CorpusKit's post-publish per-model loop
    // then calls `vector_store.rebuild_hnsw_index(model_id)` for each
    // trainable model.
    //
    // Pass `hnsw: None::<&mut InMemoryHNSWGraphMaintenance>` to disable HNSW
    // maintenance in tests that do not require a float index.

    /// ALPHA vocabulary-growth check with HNSW seam parameter.
    ///
    /// Extends `check_corpus_growth` with an optional HNSW maintenance parameter.
    /// When the vocabulary growth gate fires, `probe.reindex()` drains the same
    /// retrain path THETA uses: the retrain publishes through CorpusKit's
    /// `publish_shadow_registry_into`, and CorpusKit's post-publish per-model
    /// loop then calls `vector_store.rebuild_hnsw_index(model_id)` for each
    /// trainable model. No HNSW call fires here.
    ///
    /// The `hnsw` parameter is accepted for signature symmetry with the BETA
    /// `_with_hnsw` variant. The ALPHA cadence has no HNSW duty on this seam.
    ///
    /// `now_epoch_secs` is the injected cycle timestamp; neither the probe nor the
    /// maintenance seam may read the system clock internally.
    pub fn check_corpus_growth_with_hnsw<P, M>(
        &mut self,
        now_epoch_secs: f64,
        probe: &mut P,
        _hnsw: Option<&mut M>,
    ) where
        P: CorpusGrowthProbe,
        M: crate::hnsw_graph_maintenance::HNSWGraphMaintenance,
    {
        // The gate, with its `auto_reindex*` reports, is the one ALPHA runs. No
        // HNSW call follows: CorpusKit's post-publish loop behind
        // `probe.reindex()` rebuilds each trainable model's graph.
        self.run_growth_gate(now_epoch_secs, probe);
    }

    /// BETA weekly prune/GC with HNSW tombstone compaction and vector-generation
    /// reclamation.
    ///
    /// Extends `run_beta_cycle` with two weekly storage-GC duties:
    ///
    /// 1. `hnsw.compact_float_index_tombstones` — discards tombstoned HNSW
    ///    entries and dead edges accumulated since the last compaction, improving
    ///    cache locality and reclaiming memory for stale node slots.
    ///
    /// 2. `hnsw.reclaim_superseded_generations` — deletes vector rows whose
    ///    generation is neither the current serving generation nor an active
    ///    `'building'` shadow (rows left `'pending-reclaim'` after a shadow-swap
    ///    publish). Both operations share the same weekly cadence; running them
    ///    together avoids a separate GC pass.
    ///
    /// Both steps are non-fatal on failure — correctness is unaffected.
    pub fn run_beta_cycle_with_hnsw<M>(
        &mut self,
        now_epoch_secs: f64,
        hnsw: Option<&mut M>,
    ) -> Option<DreamingCycleReport>
    where
        M: crate::hnsw_graph_maintenance::HNSWGraphMaintenance,
    {
        // Run the base BETA cycle (age, floor and orphan prune of consolidated, co_recall_counts and last co-recall times;
        // timestamp advance, None return). Reuse the existing implementation to
        // keep the two code paths in sync.
        let result = self.run_beta_cycle(now_epoch_secs);

        // Compact HNSW tombstones: weekly GC mirrors the consolidated prune
        // cadence. Non-fatal on failure — a non-compacted graph is correct but
        // carries wasted memory from deleted-node slots.
        //
        // Reclaim superseded vector generations alongside compaction: both are
        // weekly storage-GC duties. reclaim_superseded_generations deletes
        // vector rows whose generation is neither the current serving generation
        // nor an active 'building' shadow (rows left 'pending-reclaim' after a
        // shadow-swap publish). Non-fatal on failure — reclaimable rows are
        // invisible to queries; correctness is unaffected until the next cycle.
        if let Some(m) = hnsw {
            let compacted = m.compact_float_index_tombstones(now_epoch_secs);
            self.report_hnsw_outcome("hnsw_compact", compacted, now_epoch_secs);
            let reclaimed = m.reclaim_superseded_generations(now_epoch_secs);
            self.report_hnsw_outcome("hnsw_reclaim", reclaimed, now_epoch_secs);
        }

        result
    }
}
