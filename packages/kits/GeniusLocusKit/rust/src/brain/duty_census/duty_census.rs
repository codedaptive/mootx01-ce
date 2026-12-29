// brain/duty_census/duty_census.rs — the census state of one open estate and
// its everything-dirty default.

use std::collections::{HashMap, HashSet};

use substrate_types::hlc::HLC;

use super::{DutyCalm, DutyCensusReading, SpanLaneDebt};
use crate::brain::duty_queue::DutyKind;

/// The census state of one open estate.
#[derive(Debug, Clone)]
pub struct DutyCensus {
    /// The last audit event folded; `None` until the first census of this open.
    pub cursor: Option<HLC>,
    /// Duties whose count may have changed since it was last taken.
    pub dirty: HashSet<DutyKind>,
    /// The last count taken per duty.
    pub counts: HashMap<DutyKind, usize>,
    /// The last answer `duty_debt_at` gave per duty and when, whether counted
    /// fresh, answered from `counts`, or zero for an absent prerequisite.
    pub readings: HashMap<DutyKind, DutyCensusReading>,
    /// The scopes behind the last fresh count of a scope-list duty (room
    /// ids for the room topics, wing ids for the wing lexicon, wing and room
    /// joined by U+001F for the chest re-bin), in the order the batch works them.
    /// Its length is the duty's count.
    pub owed_scopes: HashMap<DutyKind, Vec<String>>,
    /// Owed scopes whose build was refused since that count: still owed, not
    /// attempted again until the duty is counted fresh.
    pub refused_scopes: HashMap<DutyKind, HashSet<String>>,
    /// Wing-lexicon refusals held across fresh counts: wing id to (membership revision, budget).
    pub held_wing_refusals: HashMap<String, (String, usize)>,
    /// Duties whose last batch paid nothing, with the estate as it was then and their back-off.
    pub calm: HashMap<DutyKind, DutyCalm>,
    /// When this process first queued a job per duty since that duty's last claim.
    pub queued_at_millis: HashMap<DutyKind, i64>,
    pub(crate) span_lane_debt: Option<SpanLaneDebt>,
}

impl Default for DutyCensus {
    fn default() -> Self {
        Self {
            cursor: None,
            dirty: DutyKind::ALL.iter().copied().collect(),
            counts: HashMap::new(),
            readings: HashMap::new(),
            owed_scopes: HashMap::new(),
            refused_scopes: HashMap::new(),
            held_wing_refusals: HashMap::new(),
            calm: HashMap::new(),
            queued_at_millis: HashMap::new(),
            span_lane_debt: None,
        }
    }
}
