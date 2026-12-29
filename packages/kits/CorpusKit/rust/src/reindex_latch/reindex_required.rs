use super::reindex_is_owed::reindex_is_owed;
use super::reindex_marker_job::{reindex_job_payload, REINDEX_JOB_PRIORITY};
use super::{REINDEX_MANIFEST_KEY, REINDEX_STREAM_ID};
use std::collections::BTreeMap;

use persistence_kit::storage::Storage;
use persistence_kit::types::TypedValue;
use queuekit::backend::QueueBackend;
use queuekit::facade::QueueKit;
use queuekit::job::{Job, JobId, StreamId};
use substrate_types::hlc::HLCGenerator;

/// Request a full reindex on the caller's open queue. A set manifest flag
/// covers even a completed marker. Without LocusKit, only live jobs count.
/// Verify a best-effort send once; failed reads and stamp errors propagate.
pub fn reindex_required<B: QueueBackend>(
    queue: &QueueKit<B>,
    storage: &dyn Storage,
    now_millis: i64,
) -> Result<(), Box<dyn std::error::Error>> {
    let stream = StreamId(REINDEX_STREAM_ID.to_string());

    let has_manifest = storage.table_exists("manifest")
        .map_err(|e| format!("manifest lookup failed: {e:?}"))?;
    if has_manifest && reindex_is_owed(storage).map_err(|e| format!("manifest query failed: {e:?}"))? {
        return Ok(());
    }

    let has_marker = || {
        if has_manifest {
            return queue.pending_count_for_stream(&stream)
                .map(|count| count > 0)
                .map_err(|e| format!("pending count failed: {e:?}"));
        }
        queue.live_jobs(&stream)
            .map(|jobs| !jobs.is_empty())
            .map_err(|e| format!("live jobs failed: {e:?}"))
    };
    if !has_marker()? {
        // HLC node 0: upgrade-time stamping is not estate-scoped; an
        // arbitrary low node avoids colliding with the estate's own HLC
        // streams and still produces a monotone timestamp. A fresh generator's first
        // send cannot be refused; a refusal would still pass up here, before the job is
        // built, rather than trap. It is not the best-effort enqueue.
        let mut hlc_gen = HLCGenerator::new(0);
        let stamp = crate::send_hlc::send_hlc(&mut hlc_gen, now_millis)?;

        // Job id: a UUID v4 rendered as 32 lowercase hex characters, no hyphens.
        let id_raw = uuid::Uuid::new_v4()
            .simple()
            .to_string();
        let job = Job {
            id: JobId(id_raw),
            stream_id: stream.clone(),
            submitted_at: stamp,
            priority: REINDEX_JOB_PRIORITY,
            payload: reindex_job_payload(),
            extensions: serde_json::Map::new(),
        };

        // A concurrent marker also satisfies the request, even if this send fails.
        let _ = queue.send(&job);
        if !has_marker()? {
            println!(
                "  · reindex not scheduled — daily maintenance will rebuild the index.\n    Search results may be incomplete until it completes."
            );
            return Ok(());
        }
    }

    if has_manifest {
        let mut values = BTreeMap::new();
        values.insert(
            "key".to_string(),
            TypedValue::Text(REINDEX_MANIFEST_KEY.to_string()),
        );
        values.insert("value".to_string(), TypedValue::Text("1".to_string()));
        storage
            .row_store()
            .upsert("manifest", values, &["key".to_string()])
            .map_err(|e| format!("manifest upsert failed: {e:?}"))?;
    }

    Ok(())
}
