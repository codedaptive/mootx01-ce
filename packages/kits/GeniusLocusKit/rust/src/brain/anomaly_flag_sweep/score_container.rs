// brain/anomaly_flag_sweep/score_container.rs — scores one container against
// its roster. Over 150 lines: `score_container` is one 139-line function, and
// cutting it needs a logic edit.
use locus_kit::{adjectives::AdjectiveSensitivity, estate::Estate};
use queuekit::QueueCheckpointStore;
use std::collections::{BTreeMap, BTreeSet};
use substrate_ml::cohesion_roster::CohesionRoster;
use substrate_ml::shingle_similarity;

use super::roster_rows::{failure, read_roster, write_roster, RosterJson, RosterRow};
use super::{content_digest, AnomalyContainer, ANOMALY_SWEEP_MIN_ROOM_SIZE};
use crate::coordinator::GeniusLocusKitError;

/// Score one container against its roster and write the flags that
/// flipped. `whole` rescores from nothing and replaces the roster;
/// otherwise the pass is a reconcile: members gone from the container are
/// removed from the sums (their content still present unless expunged),
/// members new to it are added, and only when a removed member's old
/// content cannot be recovered is the container rescored whole. Returns the
/// count of drawers whose bit 26 changed. Shared by the whole-estate sweep
/// and the incremental duty.
pub fn score_container(
    estate: &Estate,
    checkpoints: &QueueCheckpointStore,
    container: &AnomalyContainer,
    threshold: f32,
    whole: bool,
    now: i64,
) -> Result<usize, GeniusLocusKitError> {
    let mut changed: usize = 0;
    // Sensitivity cohort gate:
    // restricted/secret drawers are EXCLUDED from the cohesion cohort
    // entirely — they neither receive bit 26 nor influence any other
    // drawer's score. Including them would let a caller without a sensitivity
    // grant plant visible probe rows and read anomalous_filter results to
    // observe lexical similarity to hidden content. Excluded rows also get
    // any stale bit 26 cleared.
    let mut drawers = Vec::new();
    let all_drawers = estate.drawers_in_container(&container.node_id).map_err(failure)?;
    let retired = all_drawers.is_empty();
    for drawer in all_drawers {
        // Adjective sensitivity: the field the read-side containment gate
        // enforces, so the cohort excludes exactly what an ungranted caller
        // cannot read (the provenance sensitivity is a separate field
        // capture does not set from the frame).
        let s = drawer.adjective_sensitivity();
        if s == AdjectiveSensitivity::Restricted || s == AdjectiveSensitivity::Secret {
            if drawer.is_anomalous() {
                changed += estate.set_anomalous_flag(&drawer.id, false, now).map_err(failure)?;
            }
        } else {
            drawers.push(drawer);
        }
    }
    // Members are visited in id order so the roster's entry order, and
    // therefore its row bytes, are deterministic.
    drawers.sort_by_key(|d| d.id.to_lowercase());

    let (roster_data, existing) = read_roster(checkpoints, &container.node_id)?;
    // A container with no drawers and no row was retired by a re-bin after
    // it joined the owed set: nothing to score, and no row is written for
    // a node the tree no longer holds.
    if retired && existing.is_none() {
        return Ok(changed);
    }
    let mut row = existing.unwrap_or_else(|| RosterRow {
        container: container.node_id.to_lowercase(),
        wing: container.wing.clone(),
        room: container.room.clone(),
        dirty: true,
        roster: RosterJson::default(),
    });
    let stored = row.roster.to_roster();

    // The reconcile plan against the stored roster.
    let live: Vec<(String, String, &str)> = drawers
        .iter()
        .map(|d| (d.id.to_lowercase(), content_digest(&d.content), d.content.as_str()))
        .collect();
    let live_digest: BTreeMap<&str, &str> = live.iter().map(|(id, digest, _)| (id.as_str(), digest.as_str())).collect();
    let mut removed: Vec<(String, String)> = Vec::new();
    let mut kept: BTreeSet<String> = BTreeSet::new();
    for entry in stored.entries() {
        if live_digest.get(entry.id.as_str()) == Some(&entry.digest.as_str()) {
            kept.insert(entry.id.clone());
        } else {
            removed.push((entry.id.clone(), entry.digest.clone()));
        }
    }
    // Old content for the removed members: a tombstoned drawer still
    // carries its content; an expunged one (zeroed) or one whose digest
    // moved cannot be subtracted exactly, so the container is rescored
    // whole.
    let mut removed_content: BTreeMap<String, String> = BTreeMap::new();
    let mut rescore_whole = whole || roster_data.is_none();
    if !rescore_whole && !removed.is_empty() {
        let ids: Vec<&str> = removed.iter().map(|(id, _)| id.as_str()).collect();
        let olds = estate.get_drawers(&ids).map_err(failure)?;
        let by_id: BTreeMap<String, &locus_kit::drawer::Drawer> = olds.iter().map(|d| (d.id.to_lowercase(), d)).collect();
        for (id, digest) in &removed {
            match by_id.get(id) {
                Some(old) if content_digest(&old.content) == *digest => {
                    removed_content.insert(id.clone(), old.content.clone());
                }
                _ => {
                    rescore_whole = true;
                    break;
                }
            }
        }
    }
    let mut roster = if rescore_whole { CohesionRoster::default() } else { stored };
    if rescore_whole {
        kept.clear();
        removed.clear();
    }

    // The pairwise work: shingle sets once per live member.
    let shingles: BTreeMap<&str, BTreeSet<String>> = live
        .iter()
        .map(|(id, _, content)| (id.as_str(), shingle_similarity::shingles(content)))
        .collect();
    let empty: BTreeSet<String> = BTreeSet::new();
    // Remove: the old content against every entry still in the roster.
    for (id, _) in &removed {
        let old = shingle_similarity::shingles(removed_content.get(id).map(String::as_str).unwrap_or(""));
        let sims: Vec<i32> = roster
            .entries()
            .iter()
            .filter(|e| e.id != *id)
            .map(|e| CohesionRoster::quantise(shingle_similarity::similarity_sets(&old, shingles.get(e.id.as_str()).unwrap_or(&empty))))
            .collect();
        roster.remove(id, &sims);
    }
    // Add: every live member the roster does not hold, in id order.
    for (id, digest, _) in &live {
        if kept.contains(id) {
            continue;
        }
        let mine = shingles.get(id.as_str()).unwrap_or(&empty);
        let sims: Vec<i32> = roster
            .entries()
            .iter()
            .map(|e| CohesionRoster::quantise(shingle_similarity::similarity_sets(mine, shingles.get(e.id.as_str()).unwrap_or(&empty))))
            .collect();
        roster.add(id, digest, &sims);
    }
    let flags: BTreeMap<String, bool> = roster.flags(threshold, ANOMALY_SWEEP_MIN_ROOM_SIZE).into_iter().collect();

    for drawer in &drawers {
        let should = *flags.get(&drawer.id.to_lowercase()).unwrap_or(&false);
        if drawer.is_anomalous() != should {
            changed += estate.set_anomalous_flag(&drawer.id, should, now).map_err(failure)?;
        }
    }
    row.roster = RosterJson::from_roster(&roster);
    row.dirty = false;
    write_roster(checkpoints, roster_data.as_deref(), &row, now)?;
    Ok(changed)
}
