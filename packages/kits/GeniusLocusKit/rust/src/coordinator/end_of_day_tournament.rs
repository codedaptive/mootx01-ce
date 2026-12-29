use super::*;

impl EstateCoordinator {
    /// Fold the day's traces into ratings. Frozen estates skip the pass; otherwise
    /// missing storage or a non-current format refuses before any trace drain or write.
    pub fn end_of_day_tournament(
        &self,
        handle: &EstateHandle,
        now_millis: i64,
    ) -> Result<crate::brain::end_of_day_tournament::TournamentReport, VerbDispatchError> {
        use crate::brain::end_of_day_tournament::{
            fold_ratings, group_contests, TournamentReport, TOURNAMENT_WINDOW_SECONDS,
        };
        use crate::estate_format::EstateFormatStore;
        if self.is_frozen_handle(handle) {
            return Ok(TournamentReport { contests: 0, rated_drawers: 0 });
        }
        let storage = self.storages.get(handle).ok_or(VerbDispatchError::EstateNotOpen {
            estate_uuid: handle.estate_uuid,
        })?;
        EstateFormatStore::require_current_on(storage.as_ref())?;
        let estate = self.estate_for_verb(handle)?;
        self.drain_recall_traces(handle, now_millis as f64 / 1000.0);
        let now_iso = persistence_kit::timestamp::format_iso8601(now_millis);
        let since_iso = persistence_kit::timestamp::format_iso8601(
            now_millis.saturating_sub(TOURNAMENT_WINDOW_SECONDS.saturating_mul(1000)));
        let traces = estate
            .recent_recall_traces(&since_iso, &now_iso)
            .map_err(|e| remap("endOfDayTournament", "", e))?;

        let contests = group_contests(&traces);
        if contests.observations.is_empty() {
            return Ok(TournamentReport { contests: 0, rated_drawers: 0 });
        }

        let participant_ids: Vec<String> =
            contests.appearances.keys().map(|id| id.to_string()).collect();
        let id_refs: Vec<&str> = participant_ids.iter().map(String::as_str).collect();
        let stored = estate
            .recall_ratings(&id_refs)
            .map_err(|e| remap("endOfDayTournament", "", e))?;
        let ratings = fold_ratings(&contests, &stored, &now_iso);
        estate
            .upsert_recall_ratings(&ratings)
            .map_err(|e| remap("endOfDayTournament", "", e))?;
        Ok(TournamentReport {
            contests: contests.observations.len(),
            rated_drawers: ratings.len(),
        })
    }
}
