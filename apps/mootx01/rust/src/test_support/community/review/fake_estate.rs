//! `FakeEstate`: a scripted review estate. It holds drawers, records each
//! expunge call, and answers each expunge from its `Script`.

use locus_kit::{adjectives::AdjectiveSensitivity as Sensitivity, drawer::Drawer};
use crate::community::review::{CommunityReviewEstate, ReviewExpungeError, ReviewExpungeOutcome};
use std::{collections::HashMap, sync::Mutex};

use super::script::Script;

#[derive(Default)]
pub struct FakeEstate {
    pub drawers: Mutex<Vec<Drawer>>,
    pub calls: Mutex<Vec<(String, String, Sensitivity, bool, i64)>>,
    pub script: Mutex<HashMap<String, Script>>,
    pub absent: Mutex<bool>,
    pub read_error: Mutex<bool>,
    pub reads: Mutex<usize>,
}
impl CommunityReviewEstate for FakeEstate {
    fn database_exists(&self) -> bool { !*self.absent.lock().unwrap() }
    fn all_drawers(&self) -> Result<Vec<Drawer>, String> {
        *self.reads.lock().unwrap() += 1;
        if *self.read_error.lock().unwrap() { return Err("unavailable".into()); }
        Ok(self.drawers.lock().unwrap().clone())
    }
    fn expunge(&self, row_id: &str, reason: &str, ceiling: Sensitivity, exportable_only: bool, now_ms: i64) -> Result<ReviewExpungeOutcome, ReviewExpungeError> {
        self.calls.lock().unwrap().push((row_id.into(), reason.into(), ceiling, exportable_only, now_ms));
        let result = match self.script.lock().unwrap().get(row_id).cloned() {
            Some(Script::Accepted) => return Err(ReviewExpungeError::EverAcceptedRefused),
            Some(Script::Other) => return Err(ReviewExpungeError::Other("failure".into())),
            Some(Script::Outcome(result)) => result,
            None => ReviewExpungeOutcome { tombstoned_count: 1, ..Default::default() },
        };
        if result.tombstoned_count > 0 {
            let mut drawers = self.drawers.lock().unwrap();
            let row = drawers.iter_mut().find(|d| d.id == row_id).unwrap();
            row.tombstoned_at = Some(now_ms);
            row.content.clear();
        }
        Ok(result)
    }
}
