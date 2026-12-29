use std::collections::HashSet;

use super::*;

impl DrawerStoreCore {
    pub(super) fn subject_debt_batch_core(
        &self,
        limit: usize,
        pipelines: &[String],
        refused_by: Option<&str>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        let debt = subject_debt_predicate(pipelines, refused_by);
        let mut window = limit;
        let mut total_flagged = 0;
        let mut healthy_seen = HashSet::new();
        let mut drawers = loop {
            let (drawers, undecodable_ids, rows_seen) = self.subject_debt_page(&debt, window)?;
            let (flagged, healthy) = self.flag_subject_not_subject(&undecodable_ids, &debt)?;
            total_flagged += flagged;
            let stuck = rows_seen.saturating_sub(drawers.len() + flagged + healthy.len());
            let new_healthy = healthy.into_iter().fold(false, |seen, id| healthy_seen.insert(id) | seen);
            let grow = flagged == 0 && !new_healthy && rows_seen == window && limit + stuck > window;
            if grow {
                window = limit + stuck;
            }
            if flagged == 0 && !grow && !new_healthy {
                break drawers;
            }
        };
        drawers.truncate(limit);
        if total_flagged > 0 {
            eprintln!("[locus_kit] WARNING: subject_debt_batch flagged {total_flagged} undecodable subject-debt rows not subject");
        }
        Ok(drawers)
    }
}
