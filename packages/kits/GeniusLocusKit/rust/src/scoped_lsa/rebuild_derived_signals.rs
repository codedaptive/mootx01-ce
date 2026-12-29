// scoped_lsa/rebuild_derived_signals.rs — EstateCoordinator::rebuild_derived_signals, the
// import-tail and reindex rebuild of wing LSA, wing lexicons and room topics.

use super::DerivedSignalRebuildReport;
use crate::{EstateCoordinator, EstateHandle};
use crate::signal_read::SignalReadError;
use corpus_kit_providers::scoped_lsa::ScopedLsaIndex;
use std::collections::HashSet;

/// The cause text of a failed build: the underlying error's own message.
fn owed_cause(error: &SignalReadError) -> String {
    match error { SignalReadError::Underlying(text) => text.clone(), other => other.to_string() }
}

impl EstateCoordinator {
    /// Import tails pass their actual source IDs; manual reindex passes an
    /// optional wing. An explicit empty source list never widens to the estate.
    /// `lexicon_build_limit` caps the wing lexicons built in this call: a
    /// touched wing past it is reported owed as `deferredToDrain` instead of
    /// built (`None` builds every touched wing, as a manual reindex does). A
    /// reindex never builds a wing whose lexicon is already current; it is
    /// reported in `current_lexicon_wings`. An import tail (a limit given)
    /// skips that test: the import wrote into every wing it touches.
    pub fn rebuild_derived_signals(&self, handle: &EstateHandle, source_ids: Option<&[String]>,
        wing_id: Option<&str>, lanes: &[String], topics_now: bool, lexicon_build_limit: Option<usize>,
        now_millis: i64) -> Result<DerivedSignalRebuildReport, SignalReadError> {
        let mut report = DerivedSignalRebuildReport { completed: true, ..Default::default() };
        let Some(corpus) = self.corpus_for(handle) else {
            report.completed = source_ids.map_or(true, |ids| ids.is_empty()) && wing_id.is_none();
            return Ok(report);
        };
        if lanes.iter().any(|v| !["all", "dense", "lsa", "lexicon", "topic", "topics"].contains(&v.as_str())) {
            return Err(SignalReadError::Underlying("invalid derived lane".into()));
        }
        let (storage, vectors, _) = corpus.scoped_lsa_resources();
        let topics = corpus_kit_providers::room_topic_store::RoomTopicStore::new(storage.clone(), vectors.clone());
        let lexicon_store = corpus_kit_providers::wing_lexicon_store::WingLexiconStore::new(storage.clone());
        let wings = self.scoped_lsa_wings(handle)?;
        let lexicon_budget = self.wing_lexicon_budget();
        if wing_id.is_some_and(|id| !wings.iter().any(|w| w.0 == id.to_lowercase())) {
            return Err(SignalReadError::Underlying("invalid wing ID".into()));
        }
        let mut selected_sources = HashSet::new();
        let lsa = lanes.iter().any(|v| ["all", "dense", "lsa"].contains(&v.as_str()));
        let lexicon = lanes.iter().any(|v| ["all", "lexicon"].contains(&v.as_str()));
        // Derived signals are optional work after the caller's rows are
        // durable: a wing whose build is refused or fails is reported owed
        // with its cause and the loop continues. Only a failure to read the
        // estate itself (the wing list, a cohort) ends the tail.
        let mut touched_wing_ids = Vec::new();
        // An import tail names its sources, so the wings and rooms it touched
        // come from those sources' own node chains: one batched drawer read
        // and a few node reads, never a wing cohort per wing of the estate.
        let mapped = source_ids.map(|ids| self.sources_placement(handle, ids)).transpose()?;
        // The currency skip belongs to reindex (`lexicon_build_limit` None).
        // An import tail wrote drawers into every wing it touches, so its
        // wings' membership has changed and none is current; asking would
        // cost a cohort read per wing to learn that.
        let import_tail = lexicon_build_limit.is_some();
        // Touched wings take the inline slots in wing-list order, chosen
        // without any read; a wing past the limit is owed to the drain.
        let mut inline_slots = 0usize;
        for (wing, _) in wings.iter().filter(|w| wing_id.map_or(true, |id| w.0 == id.to_lowercase())) {
            if mapped.as_ref().is_some_and(|m| !m.wings.contains(wing)) { continue; }
            report.touched_wings.push(wing.clone());
            touched_wing_ids.push(wing.clone());
            let past_limit = lexicon && lexicon_build_limit.is_some_and(|limit| inline_slots >= limit);
            if lexicon { inline_slots += 1; }
            if past_limit && !lsa && mapped.is_some() {
                report.owe(wing, "lexicon", "deferredToDrain");
                continue;
            }
            let cohort = self.wing_lexicon_cohort(handle, wing, 10_000_000)?;
            if mapped.is_none() { selected_sources.extend(cohort.iter().map(|r| r.id.clone())); }
            if lsa {
                match self.rebuild_wing_lsa_from(handle, wing, Self::scoped_lsa_documents(&cohort), now_millis, 10_000_000) {
                    Ok(built) if built.completed => report.rebuilt_wings.push(wing.clone()),
                    Ok(built) => report.owe(wing, "lsa", built.reason.unwrap_or_else(|| "incomplete".into())),
                    Err(error) => report.owe(wing, "lsa", owed_cause(&error)),
                }
            }
            // The duty's own guard: a lexicon is built for 3 to the coordinator's
            // `wing_lexicon_budget` admitted sources (4,096 by default). A larger wing is skipped and reported, as the census
            // reports it (`budgetExceeded`), never sent to a rebuild that
            // refuses it.
            if lexicon && cohort.len() > lexicon_budget {
                report.owe(wing, "lexicon", "budgetExceeded");
            } else if lexicon && cohort.len() >= 3 {
                if past_limit {
                    report.owe(wing, "lexicon", "deferredToDrain");
                    continue;
                }
                if !import_tail {
                    // The census's own currency test (`wing_lexicon_owed_wings`):
                    // the stored membership revision equals the revision of the
                    // cohort read above and the checkpoint is not dirty. The
                    // cohort is already in hand, so the test is one checkpoint
                    // read; a current wing skips the PPMI rebuild, which is the cost.
                    let revision = Self::wing_lexicon_revision(&cohort, wing);
                    match lexicon_store.is_current(wing, &revision) {
                        Ok(true) => { report.current_lexicon_wings.push(wing.clone()); continue; }
                        Ok(false) => {}
                        Err(error) => { report.owe(wing, "lexicon", error.to_string()); continue; }
                    }
                }
                match self.rebuild_wing_lexicon(handle, wing, now_millis / 1000, lexicon_budget) {
                    Ok(built) if built.completed => report.lexicon_wings.push(wing.clone()),
                    Ok(built) => report.owe(wing, "lexicon", built.reason.unwrap_or_else(|| "incomplete".into())),
                    Err(error) => report.owe(wing, "lexicon", owed_cause(&error)),
                }
            }
        }
        // Rooms holding a selected source. An import names its sources, so
        // its rooms are the ones those sources sit in; a room of a touched
        // wing that holds none of them is unchanged. A rebuild with no source
        // list takes every room of the wings it walked. The size and
        // selection checks run on the admitted drawer rows before any source
        // text is read, so a room under three sources costs one indexed query.
        let rooms = match &mapped {
            Some(m) => m.rooms.iter().filter(|(_, (_, wing))| touched_wing_ids.contains(wing))
                .map(|(id, (name, _))| (id.clone(), name.clone())).collect(),
            None => self.room_topic_rooms_in(handle, &touched_wing_ids)?,
        };
        if let Some(m) = &mapped { selected_sources.extend(m.sources.iter().cloned()); }
        for (room, _) in rooms {
            let eligible = self.room_topic_eligible(handle, &room, 10_000_000)?;
            if eligible.len() < 3 || !eligible.iter().any(|r| selected_sources.contains(&r.id)) { continue; }
            let cohort = self.room_topic_documents(handle, eligible)?;
            if cohort.len() < 3 || !cohort.iter().any(|r| selected_sources.contains(&r.id)) { continue; }
            if topics_now || lanes.iter().any(|v| ["topic", "topics"].contains(&v.as_str())) {
                match self.rebuild_room_topics(handle, &room, now_millis,
                    &corpus_kit_providers::room_topic_store::RoomTopicBuildOptions::default(), &std::sync::atomic::AtomicBool::new(false)) {
                    Ok(built) if built.completed => report.topic_rooms.push(room),
                    Ok(built) => {
                        report.owe(&room, "topics", built.reason.clone().unwrap_or_else(|| "incomplete".into()));
                        report.owed_topic_rooms.push(room);
                    }
                    Err(error) => { report.owe(&room, "topics", owed_cause(&error)); report.owed_topic_rooms.push(room); }
                }
            } else if topics.needs_rebuild(&room, &cohort).map_err(SignalReadError::Underlying)? { report.owed_topic_rooms.push(room); }
        }
        if lsa && source_ids.is_none() && wing_id.is_none() && report.completed {
            ScopedLsaIndex::new(storage, vectors).reclaim_estate_lsa().map_err(SignalReadError::Underlying)?;
        }
        Ok(report)
    }
}
