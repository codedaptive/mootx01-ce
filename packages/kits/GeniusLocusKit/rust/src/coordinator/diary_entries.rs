//! `EstateCoordinator::diary_entries`: Read the most-recent `last_n` diary entries for `agent_name`
//! from the estate addressed by `handle`, newest first.

use super::*;

impl EstateCoordinator {
    // MARK: - diary_entries

    /// Read the most-recent `last_n` diary entries for `agent_name` from the
    /// estate addressed by `handle`, newest first.
    ///
    /// Delegates to `Estate::read_diary`.
    pub fn diary_entries(
        &self,
        handle: &EstateHandle,
        agent_name: &str,
        last_n: usize,
    ) -> Result<Vec<DiaryEntry>, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        estate.read_diary(agent_name, last_n).map_err(|e| VerbDispatchError::from(remap("readDiaryEntries", "", e)))
    }
}
