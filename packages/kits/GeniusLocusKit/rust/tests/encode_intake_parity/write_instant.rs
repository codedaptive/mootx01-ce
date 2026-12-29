// codechi:test rit
// Past 150 lines: its six tests prove the one write-instant stamp rule across each write path, kept
// together.

use corpus_kit::content::CorpusContentSource;
use genius_locus_kit::intake::LocusDrawerContentSource;
use genius_locus_kit::{run_parallel, ParallelCaptureMode, WriteMode};

use super::support::{
    encode_job_for, enqueue_reindex, new_coordinator, observe_encode_jobs, provision_sqlite_backing,
    provision_sqlite_estate, FILED_2020, FILED_2022, WRITE_LATER,
};
use crate::encode_intake_support::{capture_frame, NOW};
use crate::scratch::ScratchDir;

const REGULAR_TEXT: &str = "regular capture probe for the queue stamp";
const MIRROR_TEXT: &str = "mirrored capture probe for both estates";
const OLD_TEXT: &str = "zirconium tube anneal schedule for the Geneva furnace";
const MID_TEXT: &str = "niobium alloy tensile results from the Basel lab";
const FRESH_TEXT: &str = "hafnium control rod inventory at the Meyrin site";
/// The model id of the Corpus Deterministic provider (`corpus.rs`,
/// `make_deterministic_provider`). The structural fingerprint lane writes rows under
/// its own model id, and the vector gate below does not select them.
const CORPUS_MODEL_ID: &str = "corpus-deterministic-v1";

/// A regular capture uses one injected instant for filing and enqueueing.
/// This checks propagation to the observed queue; the reindex tests distinguish
/// the enqueue instant from an earlier filed date.
#[test]
fn write_instant_regular_capture_job_is_stamped_at_the_capture_instant() {
    let scratch = ScratchDir::new("write-instant-regular");
    let mut coord = new_coordinator(&scratch);
    let estate = provision_sqlite_estate(&mut coord, &scratch);
    let drawer = coord
        .capture_with_mode(&estate.handle, capture_frame(REGULAR_TEXT), NOW, WriteMode::Regular)
        .expect("regular capture");
    let job = encode_job_for(&estate, &drawer.id);
    assert_eq!(job.submitted_at.physical_time, NOW, "the regular job is stamped at the write instant");
}

/// The mirror forwards one injected instant to both estates. This checks that
/// each estate's queue receives it, not separation from an earlier filed date.
#[test]
// slow: the mirrored capture of unclassified "000" content classifies through eidetic_lib::lookup_no_record_with_kind and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn write_instant_mirror_capture_stamps_both_estates_at_one_instant() {
    let source_dir = ScratchDir::new("write-instant-mirror-source");
    let target_dir = ScratchDir::new("write-instant-mirror-target");
    let mut coord = new_coordinator(&source_dir);
    let source = provision_sqlite_estate(&mut coord, &source_dir);
    let target = provision_sqlite_estate(&mut coord, &target_dir);
    let run = run_parallel(&coord, source.handle, target.handle, ParallelCaptureMode::MirrorBoth)
        .expect("parallel run over both estates");
    let drawer = run
        .capture(&mut coord, capture_frame(MIRROR_TEXT), NOW)
        .expect("mirrored capture");
    let target_job = encode_job_for(&target, &drawer.id);
    assert_eq!(target_job.submitted_at.physical_time, NOW, "the target job is stamped at the write instant");
    let source_jobs = observe_encode_jobs(source.storage.as_ref());
    assert!(!source_jobs.is_empty(), "the mirror queues a job on the source estate");
    assert!(
        source_jobs.iter().all(|job| job.submitted_at.physical_time == NOW),
        "every source job is stamped at the same write instant"
    );
}

/// A 2020 row with no vector and no queued job, reindexed at a later write. Its
/// queued job is stamped at the reindex write, not at the 2020 filed date.
#[test]
fn write_instant_collect_reindex_stamps_the_job_at_the_write_instant() {
    let scratch = ScratchDir::new("write-instant-collect");
    let mut coord = new_coordinator(&scratch);
    let estate = provision_sqlite_estate(&mut coord, &scratch);
    let drawer = coord
        .capture(&estate.handle, capture_frame(OLD_TEXT), FILED_2020)
        .expect("row-only capture of a 2020 drawer");
    let (corpus, jobs) = coord
        .collect_reindex_jobs(&estate.handle, WRITE_LATER)
        .expect("collect the reindex jobs")
        .expect("corpus registered");
    corpus.enqueue_change_batch(&jobs).expect("enqueue the reindex jobs");
    let job = encode_job_for(&estate, &drawer.id);
    assert_eq!(
        job.submitted_at.physical_time, WRITE_LATER,
        "the reindex job is stamped at the reindex write, not at the 2020 filed date"
    );
    let payload = String::from_utf8_lossy(&job.payload);
    assert!(
        !payload.contains(OLD_TEXT) && !payload.contains("filed"),
        "the reindex job is a change reference: it carries no content and no date"
    );
}

/// The sweep twin of the collect test above: the same 2020 row, swept at a later
/// write, with its queued job stamped at the sweep write rather than its filed date.
#[test]
fn write_instant_sweep_reindex_stamps_the_job_at_the_write_instant() {
    let scratch = ScratchDir::new("write-instant-sweep");
    let mut coord = new_coordinator(&scratch);
    let estate = provision_sqlite_estate(&mut coord, &scratch);
    let drawer = coord
        .capture(&estate.handle, capture_frame(OLD_TEXT), FILED_2020)
        .expect("row-only capture of a 2020 drawer");
    let (corpus, jobs, _, _) = coord
        .sweep_reindex_missing(&estate.handle, None, WRITE_LATER)
        .expect("sweep the reindex jobs")
        .expect("corpus registered");
    corpus.enqueue_change_batch(&jobs).expect("enqueue the swept jobs");
    let job = encode_job_for(&estate, &drawer.id);
    assert_eq!(
        job.submitted_at.physical_time, WRITE_LATER,
        "the swept job is stamped at the sweep write, not at the 2020 filed date"
    );
}

/// The source record's filed date is the drawer's own, on the single and on the
/// batched read. The adapter takes no write instant, so no write can move it.
#[test]
fn write_instant_source_record_keeps_the_drawer_filed_date() {
    let scratch = ScratchDir::new("write-instant-record");
    let mut coord = new_coordinator(&scratch);
    let estate = provision_sqlite_estate(&mut coord, &scratch);
    let old = coord
        .capture(&estate.handle, capture_frame(OLD_TEXT), FILED_2020)
        .expect("row-only capture of a 2020 drawer");
    let fresh = coord
        .capture(&estate.handle, capture_frame(FRESH_TEXT), NOW)
        .expect("row-only capture");
    let source = LocusDrawerContentSource::new(
        coord.estate_for(&estate.handle).expect("estate open").clone(),
    );
    let single = source
        .record(&old.id)
        .expect("single read")
        .expect("an indexable drawer has a record");
    assert_eq!(single.filed_at_millis, FILED_2020, "the single read carries the drawer's filed date");
    let batch = source
        .records_for(&[old.id.as_str(), fresh.id.as_str()])
        .expect("batched read");
    assert_eq!(
        batch.get(&old.id).map(|record| record.filed_at_millis),
        Some(FILED_2020),
        "the batched read carries the drawer's filed date"
    );
    assert_eq!(
        batch.get(&fresh.id).map(|record| record.filed_at_millis),
        Some(NOW),
        "the batched read carries the second drawer's own filed date"
    );
}

/// The Corpus provider's drained vectors file at each record's filed date. Both
/// drawers are row-only with no vector; one reindex at a later write queues them,
/// and the real production drain files their rows. The gate selects the rows the
/// Corpus provider wrote (`CORPUS_MODEL_ID`), requires at least one, and requires
/// every selected `filed_at` to equal the drawer's own filed date, not the write
/// instant. Rows the structural fingerprint lane writes under its own model id are
/// not selected; they are named in the failure message.
#[test]
fn write_instant_drained_vectors_file_at_the_record_dates() {
    let scratch = ScratchDir::new("write-instant-vectors");
    let mut coord = new_coordinator(&scratch);
    // No queue inspection needs a competing lease: let the production worker
    // acquire at mount rather than entering its peer-lease standby poll.
    let (handle, _) = provision_sqlite_backing(&mut coord, &scratch);
    // Vector dates come from the source rows; SSC facts and the wing lexicon are not inputs.
    let mid = coord
        .estate_for(&handle).expect("estate open")
        .capture(capture_frame(MID_TEXT), FILED_2022)
        .expect("row-only capture of a 2022 drawer");
    let old = coord
        .estate_for(&handle).expect("estate open")
        .capture(capture_frame(OLD_TEXT), FILED_2020)
        .expect("row-only capture of a 2020 drawer");
    enqueue_reindex(&mut coord, &handle, WRITE_LATER);
    coord.await_encode_drain(&handle).expect("the production drain runs");
    let store = coord
        .corpus_for(&handle)
        .expect("corpus registered")
        .shared_vector_store();
    for (drawer, record_date) in [(&mid, FILED_2022), (&old, FILED_2020)] {
        let rows = store.vectors_for_item(&drawer.id).expect("the vector rows read back");
        let models: Vec<&str> = rows.iter().map(|row| row.model_id.as_str()).collect();
        let corpus: Vec<i64> = rows
            .iter()
            .filter(|row| row.model_id == CORPUS_MODEL_ID)
            .map(|row| row.filed_at)
            .collect();
        assert!(
            !corpus.is_empty(),
            "the Corpus provider wrote vector rows for the drawer; model ids present: {models:?}"
        );
        assert!(
            corpus.iter().all(|at| *at == record_date),
            "the Corpus provider's rows file at the drawer's filed date {record_date}, found {corpus:?}; model ids present: {models:?}"
        );
    }
}
