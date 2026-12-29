// brain/duty_census/estate_coordinator_scopes.rs — the coordinator's owed,
// paid and refused scopes of the scope-list duties.

use crate::brain::duty_queue::DutyKind;
use crate::coordinator::{EstateCoordinator, GeniusLocusKitError};
use crate::EstateHandle;

impl EstateCoordinator {
    /// Keep `scopes` as the work list behind a fresh count of `kind` and
    /// clear its refusals: the estate may have changed what a refused scope
    /// holds. Called by the count itself. A handle that is not open gets no
    /// census.
    pub(crate) fn retain_owed_scopes(&self, handle: &EstateHandle, kind: DutyKind, scopes: Vec<String>) {
        if self.estate_for(handle).is_err() { return; }
        let mut map = self.duty_census.borrow_mut();
        let census = map.entry(*handle).or_default();
        census.owed_scopes.insert(kind, scopes);
        census.refused_scopes.remove(&kind);
    }

    /// The owed scopes of `kind` a batch may build, in work order: the list
    /// behind the current count (counted fresh first when anything that can
    /// change it was written), less the scopes refused since that count.
    pub(crate) fn duty_owed_scopes(&self, handle: &EstateHandle, kind: DutyKind, now_millis: i64) -> Result<Vec<String>, GeniusLocusKitError> {
        self.duty_debt_at(handle, kind, now_millis)?;
        let map = self.duty_census.borrow();
        let Some(census) = map.get(handle) else { return Ok(Vec::new()) };
        let refused = census.refused_scopes.get(&kind);
        Ok(census.owed_scopes.get(&kind).map(|scopes| scopes.iter()
            .filter(|scope| !refused.is_some_and(|set| set.contains(*scope)))
            .cloned().collect()).unwrap_or_default())
    }

    /// `scope` no longer owes `kind` (its batch built it, or it was found
    /// settled): it leaves the work list and the count drops with it, so
    /// the drain's "remaining" needs no recount of every other scope, and a
    /// paid wing-lexicon wing drops its held refusal. A handle
    /// that is not open gets no census.
    pub(crate) fn duty_scope_paid(&self, handle: &EstateHandle, kind: DutyKind, scope: &str) {
        if self.estate_for(handle).is_err() { return; }
        let mut map = self.duty_census.borrow_mut();
        let census = map.entry(*handle).or_default();
        if let Some(scopes) = census.owed_scopes.get_mut(&kind) {
            scopes.retain(|owed| owed != scope);
            let remaining = scopes.len();
            census.counts.insert(kind, remaining);
            if kind == DutyKind::WingLexicon {
                census.held_wing_refusals.remove(scope);
            }
        }
    }

    /// `scope`'s build of `kind` was refused: it stays owed and counted, and
    /// the batch does not attempt it again until the duty is counted fresh. A
    /// handle that is not open gets no census.
    pub(crate) fn duty_scope_refused(&self, handle: &EstateHandle, kind: DutyKind, scope: &str) {
        if self.estate_for(handle).is_err() { return; }
        self.duty_census.borrow_mut().entry(*handle).or_default()
            .refused_scopes.entry(kind).or_default().insert(scope.to_string());
    }

    pub(crate) fn hold_wing_refusal(&self, handle: &EstateHandle, wing: &str, revision: String, budget: usize) {
        if self.estate_for(handle).is_err() { return; }
        self.duty_census.borrow_mut().entry(*handle).or_default()
            .held_wing_refusals.insert(wing.to_string(), (revision, budget));
    }

    pub(crate) fn wing_refusal_held(&self, handle: &EstateHandle, wing: &str, revision: &str, budget: usize) -> bool {
        let mut map = self.duty_census.borrow_mut();
        let Some(census) = map.get_mut(handle) else { return false };
        match census.held_wing_refusals.get(wing) {
            Some((held, at)) if held == revision && *at == budget => true,
            Some(_) => { census.held_wing_refusals.remove(wing); false }
            None => false,
        }
    }

    pub(crate) fn held_wing_refusals_owed(&self, handle: &EstateHandle) -> usize {
        let budget = self.wing_lexicon_budget();
        let map = self.duty_census.borrow();
        let Some(census) = map.get(handle) else { return 0 };
        census.owed_scopes.get(&DutyKind::WingLexicon).map_or(0, |wings| wings.iter()
            .filter(|wing| census.held_wing_refusals.get(*wing).is_some_and(|(_, at)| *at == budget))
            .count())
    }
}
