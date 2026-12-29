// anomaly_sweep_duty_parity.rs
//
// The incremental anomaly-sweep duty (§ DUTY_LIFECYCLE): a room is owed a
// scoring until it is scored, and again only after a write touches it. Twin
// of `anomalyDutyScoresOnlyTouchedRooms` in AnomalyFlagSweepTests+SweepAndDuty.swift, on
// the same cohort content so both ports flag the same outlier.
//
// Pieces: touched and moved rooms in `touched_rooms`; the split phases and
// the kept owed set in `owed_set`; the other port's id spelling in
// `id_spelling`; agreement with the whole-estate sweep in
// `whole_sweep_agreement`; shared setup in `support`.

mod id_spelling;
mod owed_set;
mod support;
mod touched_rooms;
mod whole_sweep_agreement;
